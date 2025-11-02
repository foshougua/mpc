use ethers::prelude::*;
use ethers::providers::{Http, Provider};
use ethers::types::{Address as EthAddress, TransactionRequest};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::error::{MCPError, Result as MCPResult};

pub struct EthereumClient {
    provider: Provider<Http>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceInfo {
    pub address: String,
    pub eth_balance: Decimal,
    pub token_balance: Option<Decimal>,
    pub token_address: Option<String>,
    pub token_symbol: Option<String>,
    pub token_decimals: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceInfo {
    pub token_address: Option<String>,
    pub token_symbol: Option<String>,
    pub price_usd: Option<Decimal>,
    pub price_eth: Option<Decimal>,
}

impl EthereumClient {
    pub async fn new(rpc_url: &str) -> anyhow::Result<Self> {
        let provider = Provider::<Http>::try_from(rpc_url)?;

        Ok(Self { provider })
    }

    pub async fn get_eth_balance(&self, address: EthAddress) -> MCPResult<Decimal> {
        let balance = self
            .provider
            .get_balance(address, None)
            .await
            .map_err(|e| MCPError::EthereumRPC(e.to_string()))?;

        // Convert U256 to Decimal (wei to ETH)
        let balance_u256: U256 = balance;
        let balance_str = balance_u256.to_string();
        let balance_decimal = Decimal::from_str(&balance_str)
            .map_err(|_| MCPError::EthereumRPC("Failed to convert balance".to_string()))?;

        // Divide by 1e18 to get ETH
        let eth = balance_decimal / Decimal::from(1_000_000_000_000_000_000u64);

        Ok(eth)
    }

    pub async fn get_erc20_balance(
        &self,
        token_address: EthAddress,
        wallet_address: EthAddress,
    ) -> MCPResult<(Decimal, String, u8)> {
        // ERC20 ABI for balanceOf, decimals, and symbol
        let abi = include_str!("abi/ERC20.json");
        let abi: ethers::abi::Contract = serde_json::from_str(abi)
            .map_err(|e| MCPError::EthereumRPC(format!("Failed to parse ABI: {}", e)))?;

        let contract = ethers::contract::Contract::new(token_address, abi.clone(), &self.provider);

        // Get balance using balanceOf(address)
        let balance = contract
            .method::<_, U256>("balanceOf", wallet_address)
            .map_err(|e| {
                MCPError::EthereumRPC(format!("Failed to create balanceOf method: {}", e))
            })?
            .call()
            .await
            .map_err(|e| MCPError::EthereumRPC(format!("Failed to call balanceOf: {}", e)))?;

        // Get decimals
        let decimals = contract
            .method::<_, u8>("decimals", ())
            .map_err(|e| MCPError::EthereumRPC(format!("Failed to create decimals method: {}", e)))?
            .call()
            .await
            .map_err(|e| MCPError::EthereumRPC(format!("Failed to call decimals: {}", e)))?;

        // Get symbol - handle both string and bytes32 return types
        let symbol = match contract.method::<_, String>("symbol", ()) {
            Ok(method) => match method.call().await {
                Ok(result) => result,
                Err(_) => "UNKNOWN".to_string(),
            },
            Err(_) => "UNKNOWN".to_string(),
        };

        // Convert balance to Decimal
        let balance_str = balance.to_string();
        let balance_decimal = Decimal::from_str(&balance_str)
            .map_err(|_| MCPError::EthereumRPC("Failed to convert token balance".to_string()))?;

        let decimals_divisor = Decimal::from(10u64.pow(decimals as u32));
        let formatted_balance = balance_decimal / decimals_divisor;

        Ok((formatted_balance, symbol, decimals))
    }

    pub async fn simulate_swap(
        &self,
        _from_token: EthAddress,
        _to_token: EthAddress,
        _amount_in: U256,
        router_address: EthAddress,
        swap_data: Bytes,
    ) -> MCPResult<U256> {
        // Create a call transaction
        let tx = TransactionRequest::new()
            .to(router_address)
            .data(swap_data)
            .into();

        // Use eth_call to simulate without executing
        let result = self
            .provider
            .call(&tx, None)
            .await
            .map_err(|e| MCPError::EthereumRPC(e.to_string()))?;

        // Extract amount out from result (simplified - in production would parse properly)
        if result.0.len() < 32 {
            return Err(MCPError::SwapSimulation(
                "Invalid swap response".to_string(),
            ));
        }

        let amount_out = U256::from_big_endian(&result.0[..32]);
        Ok(amount_out)
    }

    pub async fn estimate_gas(&self, tx: &TransactionRequest) -> MCPResult<U256> {
        let typed_tx: ethers::types::transaction::eip2718::TypedTransaction = tx.clone().into();
        let gas = self
            .provider
            .estimate_gas(&typed_tx, None)
            .await
            .map_err(|e| MCPError::EthereumRPC(e.to_string()))?;

        Ok(gas)
    }

    pub async fn get_gas_price(&self) -> MCPResult<U256> {
        let gas_price = self
            .provider
            .get_gas_price()
            .await
            .map_err(|e| MCPError::EthereumRPC(e.to_string()))?;

        Ok(gas_price)
    }

    #[allow(dead_code)]
    pub fn get_provider(&self) -> &Provider<Http> {
        &self.provider
    }
}

// Helper to convert address string to Address
pub fn parse_address(address_str: &str) -> MCPResult<EthAddress> {
    let addr_str = address_str.trim_start_matches("0x");
    if addr_str.len() == 40 {
        EthAddress::from_str(&format!("0x{}", addr_str))
            .map_err(|_| MCPError::InvalidAddress(address_str.to_string()))
    } else {
        EthAddress::from_str(address_str)
            .map_err(|_| MCPError::InvalidAddress(address_str.to_string()))
    }
}
