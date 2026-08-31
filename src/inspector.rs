use crate::models::TransactionResult;

pub struct TransactionReport {
    pub status: String,
    pub transaction_hash: String,
    pub ledger: Option<u64>,
    pub application_order: Option<u32>,
    pub fee_bump: Option<bool>,
    pub has_envelope_xdr: bool,
    pub has_result_xdr: bool,
    pub has_result_meta_xdr: bool,
}

pub fn inspect_transaction(tx: &TransactionResult) -> TransactionReport {
    TransactionReport {
        status: tx.status.clone(),
        transaction_hash: tx.tx_hash.clone(),
        ledger: tx.ledger,
        application_order: tx.application_order,
        fee_bump: tx.fee_bump,
        has_envelope_xdr: tx.envelope_xdr.is_some(),
        has_result_xdr: tx.result_xdr.is_some(),
        has_result_meta_xdr: tx.result_meta_xdr.is_some(),
    }
}