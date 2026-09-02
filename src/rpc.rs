use anyhow::{Context, Result};
use reqwest::blocking::Client;
use serde_json::json;

use crate::models::{RpcResponse, TransactionResult, TransactionsResult, TransactionsRpcResponse};
#[derive(Debug, Clone, Copy)]
pub enum Network {
    Testnet,
    Mainnet,
}
const TESTNET_RPC_URL: &str = "https://soroban-testnet.stellar.org";
const MAINNET_RPC_URL: &str = "https://mainnet.sorobanrpc.com";

pub struct RpcClient {
    client: Client,
    url: String,
}

impl RpcClient {
    pub fn new(network: Network) -> Self {
        let default_url = match network {
            Network::Testnet => TESTNET_RPC_URL,
            Network::Mainnet => MAINNET_RPC_URL,
        };

        let url = std::env::var("SOROBAN_RPC_URL").unwrap_or_else(|_| default_url.to_string());

        Self {
            client: Client::new(),
            url,
        }
    }

    pub fn get_transaction(&self, hash: &str) -> Result<TransactionResult> {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransaction",
            "params": {
                "hash": hash
            }
        });

        let response = self
            .client
            .post(&self.url)
            .json(&request)
            .send()
            .context("Failed to connect to Stellar RPC")?;

        let status = response.status();

        let text = response
            .text()
            .context("Failed to read Stellar RPC response")?;

        let body: RpcResponse =
            serde_json::from_str(&text).context("Failed to parse Stellar RPC response")?;

        if !status.is_success() {
            anyhow::bail!("Stellar RPC returned HTTP {status}");
        }

        if let Some(error) = body.error {
            anyhow::bail!("Stellar RPC error {}: {}", error.code, error.message);
        }

        body.result
            .context("Stellar RPC response did not contain a result")
    }

    pub fn get_transactions(
        &self,
        start_ledger: Option<u64>,
        limit: u32,
        cursor: Option<String>,
    ) -> Result<TransactionsResult> {
        let mut params = serde_json::Map::new();

        if let Some(start_ledger) = start_ledger {
            params.insert("startLedger".to_string(), serde_json::json!(start_ledger));
        }

        let mut pagination = serde_json::Map::new();

        if let Some(cursor) = cursor {
            pagination.insert("cursor".to_string(), serde_json::json!(cursor));
        }

        pagination.insert("limit".to_string(), serde_json::json!(limit));

        params.insert(
            "pagination".to_string(),
            serde_json::Value::Object(pagination),
        );

        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransactions",
            "params": params
        });
        let response = self
            .client
            .post(&self.url)
            .json(&request)
            .send()
            .context("Failed to connect to Stellar RPC")?;

        let status = response.status();

        let text = response
            .text()
            .context("Failed to read Stellar RPC response")?;

        let body: TransactionsRpcResponse =
            serde_json::from_str(&text).context("Failed to parse Stellar RPC response")?;

        if !status.is_success() {
            anyhow::bail!("Stellar RPC returned HTTP {status}");
        }

        if let Some(error) = body.error {
            anyhow::bail!("Stellar RPC error {}: {}", error.code, error.message);
        }

        body.result
            .context("Stellar RPC response did not contain a result")
    }
}
