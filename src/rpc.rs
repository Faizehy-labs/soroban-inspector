use anyhow::{Context, Result};
use reqwest::blocking::Client;
use serde_json::{json, Value};

const TESTNET_RPC_URL: &str = "https://soroban-testnet.stellar.org";

pub fn get_transaction(hash: &str) -> Result<Value> {
    let client = Client::new();

    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getTransaction",
        "params": {
            "hash": hash
        }
    });

    let response = client
        .post(TESTNET_RPC_URL)
        .json(&request)
        .send()
        .context("Failed to connect to Stellar RPC")?;

    let status = response.status();

    let body: Value = response
        .json()
        .context("Failed to parse Stellar RPC response")?;

    if !status.is_success() {
        anyhow::bail!("Stellar RPC returned HTTP {status}: {body}");
    }

    Ok(body)
}