use ethers::prelude::*;
use ethers::signers::{LocalWallet, Signer};
use std::str::FromStr;

use crate::error::{MCPError, Result as MCPResult};

pub struct WalletManager {
    #[allow(dead_code)]
    wallet: Option<LocalWallet>,
}

impl WalletManager {
    pub fn new() -> Self {
        Self { wallet: None }
    }

    pub fn from_private_key(private_key: &str) -> MCPResult<Self> {
        let wallet = LocalWallet::from_str(private_key)
            .map_err(|e| MCPError::Wallet(format!("Invalid private key: {}", e)))?;

        Ok(Self {
            wallet: Some(wallet),
        })
    }

    pub fn from_env() -> MCPResult<Self> {
        let private_key = std::env::var("PRIVATE_KEY").map_err(|_| {
            MCPError::Wallet("PRIVATE_KEY environment variable not set".to_string())
        })?;

        Self::from_private_key(&private_key)
    }

    #[allow(dead_code)]
    pub async fn get_address(&self) -> MCPResult<Address> {
        Ok(self
            .wallet
            .as_ref()
            .ok_or_else(|| MCPError::Wallet("No wallet configured".to_string()))?
            .address())
    }

    #[allow(dead_code)]
    pub fn has_signer(&self) -> bool {
        self.wallet.is_some()
    }

    #[allow(dead_code)]
    pub fn get_wallet(&self) -> Option<&LocalWallet> {
        self.wallet.as_ref()
    }
}

impl Default for WalletManager {
    fn default() -> Self {
        Self::new()
    }
}
