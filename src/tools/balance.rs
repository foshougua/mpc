use ethers::types::Address;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::error::{MCPError, Result as MCPResult};
use crate::ethereum::{parse_address, EthereumClient};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetBalanceInput {
    pub address: String,
    pub token_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetBalanceOutput {
    pub address: String,
    pub eth_balance: Decimal,
    pub token_balance: Option<Decimal>,
    pub token_address: Option<String>,
    pub token_symbol: Option<String>,
    pub token_decimals: Option<u8>,
}

pub async fn get_balance(
    client: &EthereumClient,
    input: GetBalanceInput,
) -> MCPResult<GetBalanceOutput> {
    let wallet_address = parse_address(&input.address)?;

    // Get ETH balance
    let eth_balance = client.get_eth_balance(wallet_address).await?;

    // Get token balance if token_address is provided
    let (token_balance, token_symbol, token_decimals, token_address) =
        if let Some(token_addr_str) = input.token_address {
            let token_addr = parse_address(&token_addr_str)?;
            let (balance, symbol, decimals) =
                client.get_erc20_balance(token_addr, wallet_address).await?;
            (
                Some(balance),
                Some(symbol),
                Some(decimals),
                Some(token_addr),
            )
        } else {
            (None, None, None, None)
        };

    Ok(GetBalanceOutput {
        address: format!("{:#x}", wallet_address),
        eth_balance,
        token_balance,
        token_address: token_address.map(|a| format!("{:#x}", a)),
        token_symbol,
        token_decimals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ethereum::EthereumClient;

    #[test]
    fn test_parse_address() {
        // Use a well-known valid address (Vitalik's address)
        let addr_str = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
        assert!(parse_address(addr_str).is_ok());

        // Test without 0x prefix (should work as parse_address handles this)
        let addr_str_no_prefix = "d8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
        assert!(parse_address(addr_str_no_prefix).is_ok());

        // Invalid address - too short
        let addr_str_invalid = "0x123";
        assert!(parse_address(addr_str_invalid).is_err());
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_balance_eth() {
        // Use a well-known address with known balance (Vitalik's address)
        let rpc_url =
            std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

        let client = EthereumClient::new(&rpc_url).await.unwrap();

        let input = GetBalanceInput {
            address: "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2".to_string(),
            token_address: None,
        };

        let result = get_balance(&client, input).await;
        println!("result: {:?}", result);
        assert!(
            result.is_ok(),
            "Failed to get ETH balance: {:?}",
            result.err()
        );

        let output = result.unwrap();
        assert_eq!(
            output.address.to_lowercase(),
            "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"
        );
        assert!(
            output.eth_balance >= Decimal::ZERO,
            "Balance should be non-negative"
        );
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_balance_erc20() {
        // Test USDC balance for a known address
        let rpc_url =
            std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

        let client = EthereumClient::new(&rpc_url).await.unwrap();

        let input = GetBalanceInput {
            address: "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".to_string(),
            token_address: Some("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string()), // USDC
        };

        let result = get_balance(&client, input).await;
        println!("result: {:?}", result);
        assert!(
            result.is_ok(),
            "Failed to get ERC20 balance: {:?}",
            result.err()
        );

        let output = result.unwrap();
        assert!(
            output.token_balance.is_some(),
            "Token balance should be present"
        );
        assert!(
            output.token_balance.unwrap() >= Decimal::ZERO,
            "Token balance should be non-negative"
        );
    }

    #[test]
    fn test_get_balance_input_validation() {
        let input = GetBalanceInput {
            address: "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".to_string(),
            token_address: Some("invalid_address".to_string()),
        };

        // Address parsing should fail for invalid address
        assert!(parse_address(&input.token_address.unwrap()).is_err());
    }
}
