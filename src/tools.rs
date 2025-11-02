#![allow(unused_imports)]

pub mod balance;
pub mod price;
pub mod swap;

use serde::{Deserialize, Serialize};

use crate::error::Result as MCPResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "name")]
pub enum ToolCall {
    #[serde(rename = "get_balance")]
    GetBalance {
        address: String,
        token_address: Option<String>,
    },
    #[serde(rename = "get_token_price")]
    GetTokenPrice {
        token_address: Option<String>,
        token_symbol: Option<String>,
    },
    #[serde(rename = "swap_tokens")]
    SwapTokens {
        from_token: String,
        to_token: String,
        amount: String,
        slippage_tolerance: Option<f64>,
    },
}

impl ToolCall {
    #[allow(dead_code, unused_imports)]
    pub fn validate(&self) -> MCPResult<()> {
        use crate::error::MCPError;
        use ethers::types::Address;
        use std::str::FromStr;

        match self {
            ToolCall::GetBalance {
                address,
                token_address,
            } => {
                Address::from_str(address)
                    .map_err(|_| MCPError::InvalidAddress(address.clone()))?;
                if let Some(token_addr) = token_address {
                    Address::from_str(token_addr)
                        .map_err(|_| MCPError::InvalidAddress(token_addr.clone()))?;
                }
            }
            ToolCall::GetTokenPrice {
                token_address,
                token_symbol,
            } => {
                if token_address.is_none() && token_symbol.is_none() {
                    return Err(MCPError::PriceFetch(
                        "Either token_address or token_symbol must be provided".to_string(),
                    ));
                }
                if let Some(token_addr) = token_address {
                    Address::from_str(token_addr)
                        .map_err(|_| MCPError::InvalidAddress(token_addr.clone()))?;
                }
            }
            ToolCall::SwapTokens {
                from_token,
                to_token,
                amount,
                slippage_tolerance,
            } => {
                Address::from_str(from_token)
                    .map_err(|_| MCPError::InvalidAddress(from_token.clone()))?;
                Address::from_str(to_token)
                    .map_err(|_| MCPError::InvalidAddress(to_token.clone()))?;
                rust_decimal::Decimal::from_str(amount)
                    .map_err(|_| MCPError::SwapSimulation(format!("Invalid amount: {}", amount)))?;
                if let Some(slippage) = slippage_tolerance {
                    if *slippage < 0.0 || *slippage > 100.0 {
                        return Err(MCPError::SwapSimulation(
                            "Slippage tolerance must be between 0 and 100".to_string(),
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
