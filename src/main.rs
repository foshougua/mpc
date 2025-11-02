mod error;
mod ethereum;
mod mcp;
mod tools;
mod wallet;

use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    info!("Starting Ethereum Trading MCP Server");

    let server = mcp::server::MCPServer::new().await?;
    server.run().await?;

    Ok(())
}
