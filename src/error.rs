use thiserror::Error;

#[derive(Error, Debug)]
pub enum MCPError {
    #[error("Ethereum RPC error: {0}")]
    EthereumRPC(String),

    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    #[error("Token not found: {0}")]
    TokenNotFound(String),

    #[error("Price fetch error: {0}")]
    PriceFetch(String),

    #[error("Swap simulation error: {0}")]
    SwapSimulation(String),

    #[error("Wallet error: {0}")]
    Wallet(String),

    #[error("JSON-RPC error: {0}")]
    JsonRPC(String),

    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, MCPError>;
