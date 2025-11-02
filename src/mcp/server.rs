use crate::error::{MCPError, Result as MCPResult};
use crate::ethereum::EthereumClient;
use crate::tools;
use crate::wallet::WalletManager;
use anyhow::Result;
use axum::{extract::State, http::StatusCode, response::Json, routing::post, Router};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::{error, info};

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Option<serde_json::Value>,
    method: String,
    #[serde(default)]
    params: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ToolDefinition {
    name: String,
    description: String,
    input_schema: serde_json::Value,
}

#[derive(Clone)]
pub struct AppState {
    ethereum_client: Arc<EthereumClient>,
    #[allow(dead_code)]
    wallet_manager: Arc<WalletManager>,
}

impl AppState {
    pub async fn new() -> Result<Self> {
        // Get RPC URL from environment or use public endpoint
        let rpc_url =
            std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

        info!("Connecting to Ethereum RPC: {}", rpc_url);
        let ethereum_client = Arc::new(EthereumClient::new(&rpc_url).await?);

        // Initialize wallet manager (optional)
        let wallet_manager = Arc::new(WalletManager::from_env().unwrap_or_default());

        Ok(Self {
            ethereum_client,
            wallet_manager,
        })
    }
}

pub struct MCPServer {
    app_state: AppState,
}

impl MCPServer {
    pub async fn new() -> Result<Self> {
        let app_state = AppState::new().await?;
        Ok(Self { app_state })
    }

    pub async fn run(&self) -> Result<()> {
        let port = std::env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .unwrap_or(3000);

        let addr = SocketAddr::from(([0, 0, 0, 0], port));

        let app = Router::new()
            .route("/", post(handle_jsonrpc))
            .route("/health", axum::routing::get(health_check))
            .layer(CorsLayer::permissive())
            .with_state(self.app_state.clone());

        info!("MCP Server starting on http://0.0.0.0:{}", port);
        info!("Health check available at http://0.0.0.0:{}/health", port);

        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;

        Ok(())
    }
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "ethereum-trading-mcp-server"
    }))
}

async fn handle_jsonrpc(
    State(state): State<AppState>,
    Json(request): Json<JsonRpcRequest>,
) -> Result<Json<JsonRpcResponse>, StatusCode> {
    let response = match handle_request(&state, request).await {
        Ok(resp) => resp,
        Err(e) => {
            error!("Error handling request: {}", e);
            JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: None,
                result: None,
                error: Some(JsonRpcError {
                    code: -32603,
                    message: format!("Internal error: {}", e),
                    data: None,
                }),
            }
        }
    };
    Ok(Json(response))
}

async fn handle_request(state: &AppState, request: JsonRpcRequest) -> MCPResult<JsonRpcResponse> {
    let id = request.id;

    match request.method.as_str() {
        "initialize" => Ok(handle_initialize(id)),
        "tools/list" => Ok(handle_tools_list(id)),
        "tools/call" => handle_tool_call(state, id, request.params).await,
        _ => Ok(JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code: -32601,
                message: format!("Method not found: {}", request.method),
                data: None,
            }),
        }),
    }
}

fn handle_initialize(id: Option<serde_json::Value>) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id,
        result: Some(serde_json::json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {}
            },
            "serverInfo": {
                "name": "ethereum-trading-mcp-server",
                "version": "0.1.0"
            }
        })),
        error: None,
    }
}

fn handle_tools_list(id: Option<serde_json::Value>) -> JsonRpcResponse {
    let tools = vec![
        ToolDefinition {
            name: "get_balance".to_string(),
            description: "Query ETH and ERC20 token balances for a wallet address".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "address": {
                        "type": "string",
                        "description": "Wallet address to query"
                    },
                    "token_address": {
                        "type": "string",
                        "description": "Optional ERC20 token contract address"
                    }
                },
                "required": ["address"]
            }),
        },
        ToolDefinition {
            name: "get_token_price".to_string(),
            description: "Get current token price in USD or ETH".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "token_address": {
                        "type": "string",
                        "description": "Token contract address"
                    },
                    "token_symbol": {
                        "type": "string",
                        "description": "Token symbol (e.g., USDC, USDT)"
                    }
                }
            }),
        },
        ToolDefinition {
            name: "swap_tokens".to_string(),
            description: "Simulate a token swap on Uniswap V2/V3. Returns estimated output and gas costs without executing on-chain.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "from_token": {
                        "type": "string",
                        "description": "Source token contract address"
                    },
                    "to_token": {
                        "type": "string",
                        "description": "Destination token contract address"
                    },
                    "amount": {
                        "type": "string",
                        "description": "Amount to swap (as decimal string)"
                    },
                    "slippage_tolerance": {
                        "type": "number",
                        "description": "Slippage tolerance percentage (default: 0.5)"
                    }
                },
                "required": ["from_token", "to_token", "amount"]
            }),
        },
    ];

    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id,
        result: Some(serde_json::json!({
            "tools": tools
        })),
        error: None,
    }
}

async fn handle_tool_call(
    state: &AppState,
    id: Option<serde_json::Value>,
    params: serde_json::Value,
) -> MCPResult<JsonRpcResponse> {
    let tool_name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| MCPError::JsonRPC("Missing tool name".to_string()))?;

    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or(serde_json::json!({}));

    let result = match tool_name {
        "get_balance" => {
            let input: tools::balance::GetBalanceInput = serde_json::from_value(arguments)?;
            let output = tools::balance::get_balance(&state.ethereum_client, input).await?;
            serde_json::to_value(output)?
        }
        "get_token_price" => {
            let input: tools::price::GetTokenPriceInput = serde_json::from_value(arguments)?;
            let output = tools::price::get_token_price(&state.ethereum_client, input).await?;
            serde_json::to_value(output)?
        }
        "swap_tokens" => {
            let input: tools::swap::SwapTokensInput = serde_json::from_value(arguments)?;
            let output = tools::swap::swap_tokens(&state.ethereum_client, input).await?;
            serde_json::to_value(output)?
        }
        _ => {
            return Ok(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32601,
                    message: format!("Unknown tool: {}", tool_name),
                    data: None,
                }),
            });
        }
    };

    Ok(JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id,
        result: Some(serde_json::json!({
            "content": [
                {
                    "type": "text",
                    "text": serde_json::to_string_pretty(&result)?
                }
            ]
        })),
        error: None,
    })
}
