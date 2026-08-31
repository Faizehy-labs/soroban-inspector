use serde::Deserialize;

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
    pub latest_ledger_close_time: String,

    pub oldest_ledger: u64,
    pub oldest_ledger_close_time: String,

    pub ledger: Option<u64>,
    pub created_at: Option<String>,
    pub application_order: Option<u32>,
    pub fee_bump: Option<bool>,

    pub envelope_xdr: Option<String>,
    pub result_xdr: Option<String>,
    pub result_meta_xdr: Option<String>,
}