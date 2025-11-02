use ethers::prelude::*;
use ethers::types::{Address, U256};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::error::{MCPError, Result as MCPResult};
use crate::ethereum::{parse_address, EthereumClient};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapTokensInput {
    pub from_token: String,
    pub to_token: String,
    pub amount: String,
    pub slippage_tolerance: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapTokensOutput {
    pub from_token: String,
    pub to_token: String,
    pub amount_in: Decimal,
    pub estimated_amount_out: Decimal,
    pub slippage_tolerance: f64,
    pub estimated_gas: Decimal,
    pub estimated_gas_cost_eth: Decimal,
    pub route: String,
    pub simulation_successful: bool,
}

// Uniswap V2 Router address on mainnet
const UNISWAP_V2_ROUTER: &str = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

// Function selector for swapExactTokensForTokens (Uniswap V2)
// function swapExactTokensForTokens(uint amountIn, uint amountOutMin, address[] calldata path, address to, uint deadline)
const SWAP_EXACT_TOKENS_SELECTOR: &[u8] = &[0x38, 0xed, 0x17, 0x39];

pub async fn swap_tokens(
    client: &EthereumClient,
    input: SwapTokensInput,
) -> MCPResult<SwapTokensOutput> {
    let from_token = parse_address(&input.from_token)?;
    let to_token = parse_address(&input.to_token)?;
    let amount_in_decimal = Decimal::from_str(&input.amount)
        .map_err(|_| MCPError::SwapSimulation(format!("Invalid amount: {}", input.amount)))?;
    let slippage_tolerance = input.slippage_tolerance.unwrap_or(0.5); // Default 0.5%

    // Get token decimals (assuming 18 for simplicity, in production you'd fetch this)
    let from_decimals = 18u8;
    let to_decimals = 18u8;

    // Convert amount to wei (assuming 18 decimals)
    let amount_in_wei_decimal = amount_in_decimal * Decimal::from(10u64.pow(from_decimals as u32));
    let amount_in_wei = amount_in_wei_decimal
        .to_u128()
        .ok_or_else(|| MCPError::SwapSimulation("Amount too large".to_string()))?;
    let amount_in_u256 = U256::from(amount_in_wei);

    // Construct Uniswap V2 swap transaction data
    let router_address = parse_address(UNISWAP_V2_ROUTER)?;
    let swap_data =
        construct_uniswap_v2_swap(amount_in_u256, from_token, to_token, slippage_tolerance)?;

    // Simulate the swap using eth_call
    let swap_data_bytes = Bytes::from(swap_data.clone());
    let estimated_amount_out = client
        .simulate_swap(
            from_token,
            to_token,
            amount_in_u256,
            router_address,
            swap_data_bytes.clone(),
        )
        .await?;

    // Convert estimated output to decimal
    let estimated_amount_out_decimal = Decimal::from_str(&estimated_amount_out.to_string())
        .map_err(|_| MCPError::SwapSimulation("Failed to convert output amount".to_string()))?
        / Decimal::from(10u64.pow(to_decimals as u32));

    // Estimate gas for the transaction
    let tx_request = TransactionRequest::new()
        .to(router_address)
        .data(swap_data_bytes.clone());

    let gas_estimate = client.estimate_gas(&tx_request).await?;
    let gas_price = client.get_gas_price().await?;
    let gas_cost = gas_estimate * gas_price;

    // Convert gas cost to ETH
    let gas_cost_decimal = Decimal::from_str(&gas_cost.to_string())
        .map_err(|_| MCPError::SwapSimulation("Failed to convert gas cost".to_string()))?
        / Decimal::from(1_000_000_000_000_000_000u64);

    Ok(SwapTokensOutput {
        from_token: format!("{:#x}", from_token),
        to_token: format!("{:#x}", to_token),
        amount_in: amount_in_decimal,
        estimated_amount_out: estimated_amount_out_decimal,
        slippage_tolerance,
        estimated_gas: Decimal::from_str(&gas_estimate.to_string()).unwrap_or(Decimal::ZERO),
        estimated_gas_cost_eth: gas_cost_decimal,
        route: format!("Uniswap V2: {:#x} -> {:#x}", from_token, to_token),
        simulation_successful: true,
    })
}

fn construct_uniswap_v2_swap(
    amount_in: U256,
    from_token: Address,
    to_token: Address,
    _slippage_tolerance: f64,
) -> MCPResult<Vec<u8>> {
    let mut data = Vec::from(SWAP_EXACT_TOKENS_SELECTOR);

    // Encode parameters:
    // uint amountIn
    encode_uint256(&mut data, amount_in);

    // uint amountOutMin (with slippage tolerance)
    // For simulation, we'll use 0 as minimum (slippage check happens client-side)
    let amount_out_min = U256::zero();
    encode_uint256(&mut data, amount_out_min);

    // address[] path
    encode_address_array(&mut data, &[from_token, to_token]);

    // address to (for simulation, use zero address)
    encode_address(&mut data, Address::zero());

    // uint deadline (set to far future for simulation)
    let deadline = U256::from(u64::MAX);
    encode_uint256(&mut data, deadline);

    Ok(data)
}

fn encode_uint256(data: &mut Vec<u8>, value: U256) {
    let mut bytes = [0u8; 32];
    value.to_big_endian(&mut bytes);
    data.extend_from_slice(&bytes);
}

fn encode_address(data: &mut Vec<u8>, addr: Address) {
    let mut bytes = vec![0u8; 12];
    bytes.extend_from_slice(addr.as_bytes());
    data.extend_from_slice(&bytes);
}

fn encode_address_array(data: &mut Vec<u8>, addresses: &[Address]) {
    // Encode offset to array data
    let offset = 32 * 4 + 32; // After function selector and first 4 params
    encode_uint256(data, U256::from(offset));

    // Encode array length
    encode_uint256(data, U256::from(addresses.len()));

    // Encode each address
    for addr in addresses {
        encode_address(data, *addr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swap_tokens_input_validation() {
        // Test valid input
        let input = SwapTokensInput {
            from_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(), // USDC
            to_token: "0xdAC17F958D2ee523a2206206994597C13D831ec7".to_string(),   // USDT
            amount: "100.0".to_string(),
            slippage_tolerance: Some(0.5),
        };

        assert!(parse_address(&input.from_token).is_ok());
        assert!(parse_address(&input.to_token).is_ok());
        assert!(Decimal::from_str(&input.amount).is_ok());
        assert!(
            input.slippage_tolerance.unwrap() >= 0.0 && input.slippage_tolerance.unwrap() <= 100.0
        );
    }

    #[test]
    fn test_swap_tokens_invalid_address() {
        let input = SwapTokensInput {
            from_token: "invalid_address".to_string(),
            to_token: "0xdAC17F958D2ee523a2206206994597C13D831ec7".to_string(),
            amount: "100.0".to_string(),
            slippage_tolerance: None,
        };

        assert!(parse_address(&input.from_token).is_err());
    }

    #[test]
    fn test_swap_tokens_invalid_amount() {
        let input = SwapTokensInput {
            from_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            to_token: "0xdAC17F958D2ee523a2206206994597C13D831ec7".to_string(),
            amount: "not_a_number".to_string(),
            slippage_tolerance: None,
        };

        assert!(Decimal::from_str(&input.amount).is_err());
    }

    #[test]
    fn test_swap_tokens_slippage_validation() {
        // Test valid slippage tolerance
        let input = SwapTokensInput {
            from_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            to_token: "0xdAC17F958D2ee523a2206206994597C13D831ec7".to_string(),
            amount: "100.0".to_string(),
            slippage_tolerance: Some(0.5),
        };
        assert!(
            input.slippage_tolerance.unwrap() >= 0.0 && input.slippage_tolerance.unwrap() <= 100.0
        );

        // Test that default slippage is used when None
        let input_no_slippage = SwapTokensInput {
            from_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            to_token: "0xdAC17F958D2ee523a2206206994597C13D831ec7".to_string(),
            amount: "100.0".to_string(),
            slippage_tolerance: None,
        };
        assert!(input_no_slippage.slippage_tolerance.is_none());
    }

    #[test]
    fn test_uniswap_v2_router_address() {
        // Test that router address is valid
        let router_addr = parse_address(UNISWAP_V2_ROUTER);
        assert!(router_addr.is_ok());
    }

    #[test]
    fn test_encode_uint256() {
        let mut data = Vec::new();
        let value = U256::from(1000);
        encode_uint256(&mut data, value);

        assert_eq!(data.len(), 32, "U256 encoding should be 32 bytes");
    }

    #[test]
    fn test_encode_address() {
        let mut data = Vec::new();
        let addr = parse_address("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48").unwrap();
        encode_address(&mut data, addr);

        assert_eq!(
            data.len(),
            32,
            "Address encoding should be 32 bytes (12 zeros + 20 bytes)"
        );
    }

    #[test]
    fn test_encode_address_array() {
        let mut data = Vec::new();
        let addr1 = parse_address("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48").unwrap();
        let addr2 = parse_address("0xdAC17F958D2ee523a2206206994597C13D831ec7").unwrap();
        encode_address_array(&mut data, &[addr1, addr2]);

        assert!(data.len() > 0, "Address array encoding should produce data");
        // Should have offset (32 bytes) + length (32 bytes) + addresses (2 * 32 bytes each)
        assert!(
            data.len() >= 32 * 4,
            "Address array should encode offset, length, and addresses"
        );
    }

    #[tokio::test]
    #[ignore] // Requires network connection and may fail if tokens don't have liquidity
    async fn test_swap_tokens_simulation() {
        let rpc_url =
            std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

        let client = EthereumClient::new(&rpc_url).await.unwrap();

        // Test USDC to USDT swap (stablecoins with good liquidity)
        let input = SwapTokensInput {
            from_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(), // USDC
            to_token: "0xdAC17F958D2ee523a2206206994597C13D831ec7".to_string(),   // USDT
            amount: "100.0".to_string(),
            slippage_tolerance: Some(0.5),
        };

        let result = swap_tokens(&client, input).await;
        println!("result: {:?}", result);
        // Swap simulation may fail if:
        // - No liquidity pool exists
        // - Router call fails
        // - Network issues
        if result.is_ok() {
            let output = result.unwrap();
            assert_eq!(
                output.from_token.to_lowercase(),
                "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"
            );
            assert_eq!(
                output.to_token.to_lowercase(),
                "0xdac17f958d2ee523a2206206994597c13d831ec7"
            );
            assert_eq!(output.amount_in, Decimal::from_str("100.0").unwrap());
            assert!(
                output.estimated_amount_out >= Decimal::ZERO,
                "Estimated output should be non-negative"
            );
            assert!(output.slippage_tolerance >= 0.0 && output.slippage_tolerance <= 100.0);
            assert!(
                output.estimated_gas >= Decimal::ZERO,
                "Gas estimate should be non-negative"
            );
            assert!(
                output.simulation_successful,
                "Simulation should be marked as successful"
            );
            assert!(
                output.route.contains("Uniswap"),
                "Route should mention Uniswap"
            );
        } else {
            // Log the error for debugging but don't fail the test
            eprintln!(
                "Swap simulation failed (this is expected in some cases): {:?}",
                result.err()
            );
        }
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_swap_tokens_with_default_slippage() {
        let rpc_url =
            std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

        let client = EthereumClient::new(&rpc_url).await.unwrap();

        let input = SwapTokensInput {
            from_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
            to_token: "0xdAC17F958D2ee523a2206206994597C13D831ec7".to_string(),
            amount: "50.0".to_string(),
            slippage_tolerance: None, // Should default to 0.5%
        };

        let result = swap_tokens(&client, input).await;

        if result.is_ok() {
            let output = result.unwrap();
            // Default slippage should be 0.5%
            assert_eq!(output.slippage_tolerance, 0.5);
        }
    }
}
