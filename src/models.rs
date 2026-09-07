use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpcResponse {
    pub result: Option<TransactionResult>,
    pub error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionResult {
    pub status: String,
    pub tx_hash: String,

    pub latest_ledger: u64,
    pub oldest_ledger: u64,

    pub ledger: Option<u64>,
    pub created_at: Option<serde_json::Value>,
    pub application_order: Option<u32>,
    pub fee_bump: Option<bool>,

    pub envelope_xdr: Option<String>,
    pub result_xdr: Option<String>,
    pub result_meta_xdr: Option<String>,

    pub diagnostic_events_xdr: Option<Vec<String>>,
    pub events: Option<TransactionEvents>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionEvents {
    pub transaction_events_xdr: Option<Vec<String>>,
    pub contract_events_xdr: Option<Vec<Vec<String>>>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTransaction {
    pub status: String,
    pub tx_hash: String,
    pub application_order: Option<u32>,
    pub fee_bump: Option<bool>,
    pub ledger: Option<u64>,
    pub created_at: Option<u64>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionsResult {
    pub transactions: Vec<ListTransaction>,
    pub latest_ledger: u64,
    pub oldest_ledger: u64,
    pub cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionsRpcResponse {
    pub result: Option<TransactionsResult>,
    pub error: Option<RpcError>,
}
