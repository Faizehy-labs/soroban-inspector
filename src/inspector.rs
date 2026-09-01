use crate::models::TransactionResult;
use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use stellar_xdr::{
    FeeBumpTransactionInnerTx,
    Limits,
    OperationBody,
    ReadXdr,
    TransactionEnvelope,
};

pub struct TransactionReport {
    pub status: String,
    pub transaction_hash: String,
    pub ledger: Option<u64>,
    pub application_order: Option<u32>,
    pub fee_bump: Option<bool>,
    pub created_at: Option<String>,
    pub latest_ledger: u64,
    pub oldest_ledger: u64,
    pub has_envelope_xdr: bool,
    pub has_result_xdr: bool,
    pub has_result_meta_xdr: bool,
    pub operation_count: Option<usize>,
    pub operation_type: Option<String>,
    pub operation_detail: Option<String>,
    pub source_account: Option<String>,
pub fee: Option<i64>,
pub sequence_number: Option<i64>,
}

pub fn inspect_transaction(tx: &TransactionResult) -> TransactionReport {
    let operation_info = tx
        .envelope_xdr
        .as_ref()
        .and_then(|xdr| decode_operation_info(xdr).ok());

    let transaction_info = tx
        .envelope_xdr
        .as_ref()
        .and_then(|xdr| decode_transaction_info(xdr).ok());

    let (operation_count, operation_type, operation_detail) = match operation_info {
        Some(info) => (Some(info.0), info.1, info.2),
        None => (None, None, None),
    };

    let (source_account, fee, sequence_number) = match transaction_info {
        Some(info) => (info.0, info.1, info.2),
        None => (None, None, None),
    };

    TransactionReport {
        status: tx.status.clone(),
        transaction_hash: tx.tx_hash.clone(),
        ledger: tx.ledger,
        application_order: tx.application_order,
        fee_bump: tx.fee_bump,
        created_at: tx.created_at.clone(),
        latest_ledger: tx.latest_ledger,
        oldest_ledger: tx.oldest_ledger,
        has_envelope_xdr: tx.envelope_xdr.is_some(),
        has_result_xdr: tx.result_xdr.is_some(),
        has_result_meta_xdr: tx.result_meta_xdr.is_some(),
        operation_count,
        operation_type,
        operation_detail,
        source_account,
        fee,
        sequence_number,
    }
}
fn decode_transaction_info(
    xdr: &str,
) -> Result<(Option<String>, Option<i64>, Option<i64>)> {
    let bytes = STANDARD
        .decode(xdr)
        .context("Failed to decode Base64 XDR")?;

    let envelope = TransactionEnvelope::from_xdr(&bytes, Limits::none())
        .context("Failed to decode transaction envelope XDR")?;

    match envelope {
        TransactionEnvelope::Tx(tx) => {
            let source_account = match tx.tx.source_account {
    stellar_xdr::MuxedAccount::Ed25519(key) => {
        stellar_strkey::ed25519::PublicKey(key.0).to_string().to_string()
    }
    stellar_xdr::MuxedAccount::MuxedEd25519(account) => {
        format!("Muxed account: {:?}", account)
    }
};
            let fee = tx.tx.fee as i64;
            let sequence_number = i64::from(tx.tx.seq_num);

            Ok((
                Some(source_account),
                Some(fee),
                Some(sequence_number),
            ))
        }

        TransactionEnvelope::TxV0(tx) => {
           let source_account =
    stellar_strkey::ed25519::PublicKey(tx.tx.source_account_ed25519.0)
        .to_string()
        .to_string();
            let fee = tx.tx.fee as i64;
            let sequence_number = i64::from(tx.tx.seq_num);

            Ok((
                Some(source_account),
                Some(fee),
                Some(sequence_number),
            ))
        }

        TransactionEnvelope::TxFeeBump(tx) => {
            match tx.tx.inner_tx {
                FeeBumpTransactionInnerTx::Tx(inner) => {
                  let source_account = match inner.tx.source_account {
    stellar_xdr::MuxedAccount::Ed25519(key) => {
        stellar_strkey::ed25519::PublicKey(key.0).to_string().to_string()
    }
    stellar_xdr::MuxedAccount::MuxedEd25519(account) => {
        format!("Muxed account: {:?}", account)
    }
};
                    let fee = inner.tx.fee as i64;
                    let sequence_number = i64::from(inner.tx.seq_num);

                    Ok((
                        Some(source_account),
                        Some(fee),
                        Some(sequence_number),
                    ))
                }
            }
        }
    }
}
fn decode_operation_info(xdr: &str) -> Result<(usize, Option<String>, Option<String>)> {
    let bytes = STANDARD
        .decode(xdr)
        .context("Failed to decode Base64 XDR")?;

    let envelope = TransactionEnvelope::from_xdr(&bytes, Limits::none())
        .context("Failed to decode transaction envelope XDR")?;

    let operations = match envelope {
        TransactionEnvelope::Tx(tx) => tx.tx.operations,
        TransactionEnvelope::TxV0(tx) => tx.tx.operations,
        TransactionEnvelope::TxFeeBump(tx) => {
            match tx.tx.inner_tx {
                FeeBumpTransactionInnerTx::Tx(inner) => inner.tx.operations,
            }
        }
    };

    let count = operations.len();

    let operation_type = operations
        .first()
        .map(|operation| operation.body.name().to_string());

    let operation_detail = operations.first().and_then(|operation| {
        match &operation.body {
            OperationBody::ManageData(op) => {
                let data_name = String::from_utf8_lossy(op.data_name.as_ref());

                let data_value = match &op.data_value {
                  Some(value) => hex::encode(<stellar_xdr::DataValue as AsRef<[u8]>>::as_ref(value)),
                    None => "None".to_string(),
                };

                Some(format!(
                    "Data name: {}, Data value: {}",
                    data_name, data_value
                ))
            }

            _ => None,
        }
    });

    Ok((count, operation_type, operation_detail))
}