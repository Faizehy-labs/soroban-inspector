use crate::models::TransactionResult;
use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, Utc};
use stellar_xdr::{FeeBumpTransactionInnerTx, Limits, OperationBody, ReadXdr, TransactionEnvelope};

#[derive(serde::Serialize)]
pub struct OperationReport {
    pub operation_type: String,
    pub operation_detail: Option<String>,
    pub contract: Option<String>,
    pub function: Option<String>,
    pub arguments: Vec<String>,
}

#[derive(serde::Serialize)]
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
    pub diagnostic_events: Vec<String>,
    pub transaction_events: Vec<String>,
    pub contract_events: Vec<String>,
    pub operations: Vec<OperationReport>,
    pub source_account: Option<String>,
    pub fee: Option<i64>,
    pub fee_xlm: Option<String>,
    pub sequence_number: Option<i64>,
    pub result_code: Option<String>,
    pub result_fee_charged: Option<i64>,
    pub result_meta_summary: Option<String>,
}

pub fn inspect_transaction(tx: &TransactionResult) -> TransactionReport {
    let operations = match &tx.envelope_xdr {
        Some(xdr) => match decode_operations(xdr) {
            Ok(operations) => operations,
            Err(error) => vec![OperationReport {
                operation_type: "DecodeError".to_string(),
                operation_detail: Some(format!("Failed to decode operations: {error}")),
                contract: None,
                function: None,
                arguments: Vec::new(),
            }],
        },
        None => Vec::new(),
    };

    let diagnostic_events = tx
        .diagnostic_events_xdr
        .as_ref()
        .map(|events| decode_diagnostic_events(events))
        .unwrap_or_default();

    let transaction_events = tx
        .events
        .as_ref()
        .and_then(|events| events.transaction_events_xdr.as_ref())
        .map(|events| decode_transaction_event_list(events))
        .unwrap_or_default();

    let contract_events = tx
        .events
        .as_ref()
        .and_then(|events| events.contract_events_xdr.as_ref())
        .map(|groups| {
            groups
                .iter()
                .flat_map(|events| decode_contract_event_list(events))
                .collect()
        })
        .unwrap_or_default();

    let result_meta_summary = match &tx.result_meta_xdr {
        Some(xdr) => match decode_result_meta(xdr) {
            Ok(summary) => Some(summary),
            Err(error) => Some(format!("Metadata decode failed: {error}")),
        },
        None => None,
    };

    let transaction_info = match &tx.envelope_xdr {
        Some(xdr) => match decode_transaction_info(xdr) {
            Ok(info) => Some(info),
            Err(_) => None,
        },
        None => None,
    };

    let (source_account, fee, sequence_number) = match transaction_info {
        Some((source_account, fee, sequence_number)) => (source_account, fee, sequence_number),
        None => (None, None, None),
    };

    let (result_code, result_fee_charged) = match &tx.result_xdr {
        Some(xdr) => match decode_result_xdr(xdr) {
            Ok(result) => result,
            Err(error) => (Some(format!("Result decode failed: {error}")), None),
        },
        None => (None, None),
    };

    TransactionReport {
        status: tx.status.clone(),
        transaction_hash: tx.tx_hash.clone(),
        ledger: tx.ledger,
        application_order: tx.application_order,
        fee_bump: tx.fee_bump,

        created_at: tx.created_at.as_ref().and_then(|timestamp| {
            let seconds = timestamp.as_str().and_then(|s| s.parse::<i64>().ok())?;

            DateTime::<Utc>::from_timestamp(seconds, 0)
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
        }),

        latest_ledger: tx.latest_ledger,
        oldest_ledger: tx.oldest_ledger,

        has_envelope_xdr: tx.envelope_xdr.is_some(),
        has_result_xdr: tx.result_xdr.is_some(),
        has_result_meta_xdr: tx.result_meta_xdr.is_some(),

        diagnostic_events,
        transaction_events,
        contract_events,
        operations,

        source_account,
        fee,
        fee_xlm: fee.map(|value| format!("{:.7} XLM", value as f64 / 10_000_000.0)),
        sequence_number,

        result_code,
        result_fee_charged,
        result_meta_summary,
    }
}

fn decode_transaction_info(xdr: &str) -> Result<(Option<String>, Option<i64>, Option<i64>)> {
    let bytes = STANDARD
        .decode(xdr)
        .context("Failed to decode Base64 XDR")?;

    let envelope = TransactionEnvelope::from_xdr(&bytes, Limits::none())
        .context("Failed to decode transaction envelope XDR")?;

    match envelope {
        TransactionEnvelope::Tx(tx) => {
            let source_account = format_muxed_account(&tx.tx.source_account);

            let fee = tx.tx.fee as i64;
            let sequence_number = i64::from(tx.tx.seq_num);

            Ok((Some(source_account), Some(fee), Some(sequence_number)))
        }

        TransactionEnvelope::TxV0(tx) => {
            let source_account = stellar_strkey::ed25519::PublicKey(tx.tx.source_account_ed25519.0)
                .to_string()
                .to_string();

            let fee = tx.tx.fee as i64;
            let sequence_number = i64::from(tx.tx.seq_num);

            Ok((Some(source_account), Some(fee), Some(sequence_number)))
        }

        TransactionEnvelope::TxFeeBump(tx) => match tx.tx.inner_tx {
            FeeBumpTransactionInnerTx::Tx(inner) => {
                let source_account = format_muxed_account(&inner.tx.source_account);

                let fee = inner.tx.fee as i64;
                let sequence_number = i64::from(inner.tx.seq_num);

                Ok((Some(source_account), Some(fee), Some(sequence_number)))
            }
        },
    }
}

fn format_muxed_account(account: &stellar_xdr::MuxedAccount) -> String {
    match account {
        stellar_xdr::MuxedAccount::Ed25519(key) => stellar_strkey::ed25519::PublicKey(key.0)
            .to_string()
            .to_string(),

        stellar_xdr::MuxedAccount::MuxedEd25519(account) => stellar_strkey::ed25519::MuxedAccount {
            ed25519: account.ed25519.0,
            id: account.id,
        }
        .to_string()
        .to_string(),
    }
}

fn decode_operations(xdr: &str) -> Result<Vec<OperationReport>> {
    let bytes = STANDARD
        .decode(xdr)
        .context("Failed to decode Base64 XDR")?;

    let envelope = TransactionEnvelope::from_xdr(&bytes, Limits::none())
        .context("Failed to decode transaction envelope XDR")?;

    let operations = match envelope {
        TransactionEnvelope::Tx(tx) => tx.tx.operations,

        TransactionEnvelope::TxV0(tx) => tx.tx.operations,

        TransactionEnvelope::TxFeeBump(tx) => match tx.tx.inner_tx {
            FeeBumpTransactionInnerTx::Tx(inner) => inner.tx.operations,
        },
    };

    let mut reports = Vec::new();

    for operation in operations {
        let operation_type = operation.body.name().to_string();

        let mut contract = None;
        let mut function = None;
        let mut arguments = Vec::new();

        let operation_detail = match &operation.body {
            OperationBody::ManageData(op) => {
                let data_name = String::from_utf8_lossy(op.data_name.as_ref());

                let data_value = match &op.data_value {
                    Some(value) => {
                        hex::encode(<stellar_xdr::DataValue as AsRef<[u8]>>::as_ref(value))
                    }
                    None => "None".to_string(),
                };

                Some(format!("Data name: {data_name}, Data value: {data_value}"))
            }

            OperationBody::Payment(op) => {
                let destination = format_muxed_account(&op.destination);

                let amount_xlm = op.amount as f64 / 10_000_000.0;

                Some(format!(
                    "Destination: {destination}, Amount: {} stroops ({amount_xlm:.7} XLM), Asset: {:?}",
                    op.amount, op.asset
                ))
            }

            OperationBody::InvokeHostFunction(op) => match &op.host_function {
                stellar_xdr::HostFunction::InvokeContract(args) => {
                    contract = Some(format_sc_address(&args.contract_address));

                    function =
                        Some(String::from_utf8_lossy(args.function_name.as_ref()).to_string());

                    arguments = args.args.iter().map(format_scval).collect::<Vec<_>>();

                    Some(format!(
                        "Contract: {}\nFunction: {}\nArguments:\n{}",
                        contract.as_deref().unwrap_or("N/A"),
                        function.as_deref().unwrap_or("N/A"),
                        arguments
                            .iter()
                            .enumerate()
                            .map(|(index, arg)| format!("    {}. {}", index + 1, arg))
                            .collect::<Vec<_>>()
                            .join("\n")
                    ))
                }

                other => Some(format!("Host function: {other:?}")),
            },

            _ => None,
        };

        reports.push(OperationReport {
            operation_type,
            operation_detail,
            contract,
            function,
            arguments,
        });
    }

    Ok(reports)
}

fn format_sc_address(address: &stellar_xdr::ScAddress) -> String {
    match address {
        stellar_xdr::ScAddress::Account(account_id) => match &account_id.0 {
            stellar_xdr::PublicKey::PublicKeyTypeEd25519(key) => {
                stellar_strkey::ed25519::PublicKey(key.0)
                    .to_string()
                    .to_string()
            }
        },

        stellar_xdr::ScAddress::Contract(hash) => stellar_strkey::Contract(hash.0.clone().into())
            .to_string()
            .to_string(),

        other => format!("{other:?}"),
    }
}
fn format_u128(value: &stellar_xdr::UInt128Parts) -> String {
    let value = (u128::from(value.hi) << 64) | u128::from(value.lo);
    value.to_string()
}

fn format_i128(value: &stellar_xdr::Int128Parts) -> String {
    let value = (i128::from(value.hi) << 64) | i128::from(value.lo);
    value.to_string()
}

fn format_scval(value: &stellar_xdr::ScVal) -> String {
    match value {
        stellar_xdr::ScVal::Void => "Void".to_string(),

        stellar_xdr::ScVal::Bool(value) => {
            format!("Bool({value})")
        }

        stellar_xdr::ScVal::U32(value) => {
            format!("U32({value})")
        }

        stellar_xdr::ScVal::I32(value) => {
            format!("I32({value})")
        }

        stellar_xdr::ScVal::U64(value) => {
            format!("U64({value})")
        }

        stellar_xdr::ScVal::I64(value) => {
            format!("I64({value})")
        }

        stellar_xdr::ScVal::U128(value) => {
            format!("U128({})", format_u128(value))
        }

        stellar_xdr::ScVal::I128(value) => {
            format!("I128({})", format_i128(value))
        }

        stellar_xdr::ScVal::U256(value) => {
            format!("U256({value})")
        }

        stellar_xdr::ScVal::I256(value) => {
            format!("I256({value})")
        }
        stellar_xdr::ScVal::Symbol(value) => {
            format!("Symbol({})", String::from_utf8_lossy(value.as_ref()))
        }

        stellar_xdr::ScVal::String(value) => {
            format!("String({})", String::from_utf8_lossy(value.as_ref()))
        }

        stellar_xdr::ScVal::Bytes(value) => {
            format!(
                "Bytes(0x{})",
                hex::encode(<stellar_xdr::ScBytes as AsRef<[u8]>>::as_ref(value))
            )
        }

        stellar_xdr::ScVal::Address(address) => {
            format!("Address({})", format_sc_address(address))
        }

        stellar_xdr::ScVal::Vec(values) => match values {
            Some(values) => {
                let items = values
                    .iter()
                    .map(format_scval)
                    .collect::<Vec<_>>()
                    .join(", ");

                format!("Vec([{items}])")
            }

            None => "Vec(None)".to_string(),
        },

        stellar_xdr::ScVal::Map(values) => match values {
            Some(values) => {
                let entries = values
                    .iter()
                    .map(|entry| {
                        format!("{}: {}", format_scval(&entry.key), format_scval(&entry.val))
                    })
                    .collect::<Vec<_>>()
                    .join(", ");

                format!("Map({{{entries}}})")
            }

            None => "Map(None)".to_string(),
        },

        other => format!("{other:?}"),
    }
}

fn decode_result_xdr(xdr: &str) -> Result<(Option<String>, Option<i64>)> {
    let bytes = STANDARD
        .decode(xdr)
        .context("Failed to decode result Base64 XDR")?;

    let result = stellar_xdr::TransactionResult::from_xdr(&bytes, Limits::none())
        .context("Failed to decode transaction result XDR")?;

    let code = result.result.name().to_string();

    Ok((Some(code), Some(result.fee_charged)))
}

fn decode_diagnostic_events(events: &[String]) -> Vec<String> {
    events
        .iter()
        .enumerate()
        .map(|(index, event)| match STANDARD.decode(event) {
            Ok(bytes) => match stellar_xdr::DiagnosticEvent::from_xdr(&bytes, Limits::none()) {
                Ok(diagnostic) => match &diagnostic.event.body {
                    stellar_xdr::ContractEventBody::V0(v0) => {
                        let topics = v0
                            .topics
                            .iter()
                            .map(format_scval)
                            .collect::<Vec<_>>()
                            .join(", ");

                        let data = format_scval(&v0.data);

                        format!(
                            "Diagnostic event {}:\n\
                                           successful_call: {}\n\
                                           type: {:?}\n\
                                           topics: [{}]\n\
                                           data: {}",
                            index + 1,
                            diagnostic.in_successful_contract_call,
                            diagnostic.event.type_,
                            topics,
                            data
                        )
                    }
                },

                Err(error) => {
                    format!(
                        "Diagnostic event {}: XDR decode failed: {}",
                        index + 1,
                        error
                    )
                }
            },

            Err(error) => {
                format!("Diagnostic event {}: invalid Base64: {}", index + 1, error)
            }
        })
        .collect()
}

fn decode_transaction_event_list(events: &[String]) -> Vec<String> {
    events
        .iter()
        .enumerate()
        .map(|(index, event_xdr)| decode_transaction_event(index + 1, event_xdr))
        .collect()
}

fn decode_transaction_event(index: usize, xdr: &str) -> String {
    match STANDARD.decode(xdr) {
        Ok(bytes) => match stellar_xdr::TransactionEvent::from_xdr(&bytes, Limits::none()) {
            Ok(event) => match &event.event.body {
                stellar_xdr::ContractEventBody::V0(v0) => {
                    let topics = v0
                        .topics
                        .iter()
                        .map(format_scval)
                        .collect::<Vec<_>>()
                        .join(", ");

                    let data = format_scval(&v0.data);

                    format!(
                        "Transaction event {index}:\n\
                                   stage: {:?}\n\
                                   type: {:?}\n\
                                   topics: [{topics}]\n\
                                   data: {data}",
                        event.stage, event.event.type_,
                    )
                }
            },

            Err(error) => format!("Transaction event {index}: XDR decode failed: {error}"),
        },

        Err(error) => format!("Transaction event {index}: invalid Base64: {error}"),
    }
}

fn decode_contract_event_list(events: &[String]) -> Vec<String> {
    events
        .iter()
        .enumerate()
        .map(|(index, event_xdr)| decode_contract_event(index + 1, event_xdr))
        .collect()
}

fn decode_contract_event(index: usize, xdr: &str) -> String {
    match STANDARD.decode(xdr) {
        Ok(bytes) => match stellar_xdr::ContractEvent::from_xdr(&bytes, Limits::none()) {
            Ok(event) => match &event.body {
                stellar_xdr::ContractEventBody::V0(v0) => {
                    let topics = v0
                        .topics
                        .iter()
                        .map(format_scval)
                        .collect::<Vec<_>>()
                        .join(", ");

                    let data = format_scval(&v0.data);

                    format!(
                        "Contract event {index}:\n\
                                 type: {:?}\n\
                                 topics: [{topics}]\n\
                                 data: {data}",
                        event.type_,
                    )
                }
            },

            Err(error) => format!("Contract event {index}: XDR decode failed: {error}"),
        },

        Err(error) => format!("Contract event {index}: invalid Base64: {error}"),
    }
}

fn decode_result_meta(xdr: &str) -> Result<String> {
    let bytes = STANDARD
        .decode(xdr)
        .context("Failed to decode metadata Base64 XDR")?;

    let meta = stellar_xdr::TransactionMeta::from_xdr(&bytes, Limits::none())
        .context("Failed to decode transaction metadata XDR")?;

    Ok(format!("Meta version: {:?}", meta.name()))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_scval_formats_basic_values() {
        assert_eq!(format_scval(&stellar_xdr::ScVal::Void), "Void");
        assert_eq!(format_scval(&stellar_xdr::ScVal::Bool(true)), "Bool(true)");
        assert_eq!(format_scval(&stellar_xdr::ScVal::U64(100)), "U64(100)");
    }

    #[test]
    fn format_scval_formats_nested_vec() {
        let nested = stellar_xdr::ScVec::from(
            stellar_xdr::VecM::try_from(vec![
                stellar_xdr::ScVal::U32(42),
                stellar_xdr::ScVal::Void,
            ])
            .unwrap(),
        );

        let value = stellar_xdr::ScVal::Vec(Some(stellar_xdr::ScVec::from(
            stellar_xdr::VecM::try_from(vec![
                stellar_xdr::ScVal::U64(100),
                stellar_xdr::ScVal::Bool(true),
                stellar_xdr::ScVal::Vec(Some(nested)),
            ])
            .unwrap(),
        )));

        assert_eq!(
            format_scval(&value),
            "Vec([U64(100), Bool(true), Vec([U32(42), Void])])"
        );
    }

    #[test]
    fn format_scval_formats_nested_map() {
        let name = stellar_xdr::ScString::from(
            stellar_xdr::StringM::try_from("alice".to_string()).unwrap(),
        );

        let entries = stellar_xdr::VecM::try_from(vec![
            stellar_xdr::ScMapEntry {
                key: stellar_xdr::ScVal::Symbol(stellar_xdr::ScSymbol::try_from("name").unwrap()),
                val: stellar_xdr::ScVal::String(name),
            },
            stellar_xdr::ScMapEntry {
                key: stellar_xdr::ScVal::Symbol(stellar_xdr::ScSymbol::try_from("amount").unwrap()),
                val: stellar_xdr::ScVal::U64(100),
            },
        ])
        .unwrap();

        let value = stellar_xdr::ScVal::Map(Some(stellar_xdr::ScMap::from(entries)));

        assert_eq!(
            format_scval(&value),
            "Map({Symbol(name): String(alice), Symbol(amount): U64(100)})"
        );
    }

    #[test]
    fn format_scval_formats_empty_vec_and_map() {
        let empty_vec = stellar_xdr::ScVal::Vec(Some(stellar_xdr::ScVec::from(
            stellar_xdr::VecM::try_from(Vec::<stellar_xdr::ScVal>::new()).unwrap(),
        )));

        assert_eq!(format_scval(&empty_vec), "Vec([])");

        let empty_map = stellar_xdr::ScVal::Map(Some(stellar_xdr::ScMap::from(
            stellar_xdr::VecM::try_from(Vec::<stellar_xdr::ScMapEntry>::new()).unwrap(),
        )));

        assert_eq!(format_scval(&empty_map), "Map({})");
    }
    #[test]
    fn inspect_successful_mint_fixture() {
        let raw = include_str!("../fixtures/successful-mint.json");

        let rpc_response: crate::models::RpcResponse = serde_json::from_str(raw).unwrap();

        let tx = rpc_response.result.unwrap();
        let report = inspect_transaction(&tx);

        assert_eq!(report.status, "SUCCESS");
        assert_eq!(
            report.transaction_hash,
            "6f29aecbae2c0b31fa9bf480d46dae7bb57dba4ef0442f32ed76694752c9caeb"
        );
        assert_eq!(report.ledger, Some(4_449_000));
        assert_eq!(report.application_order, Some(2));
        assert_eq!(report.fee_bump, Some(false));

        assert_eq!(
            report.created_at.as_deref(),
            Some("2026-09-01 13:16:27 UTC")
        );

        assert_eq!(
            report.source_account.as_deref(),
            Some("GAVTKZMBZRBGN2AILOGLOUSH5LY4KPB4GBTHKKVOPYKLSGD3VBT3G5GO")
        );

        assert_eq!(report.fee, Some(43_998));
        assert_eq!(report.fee_xlm.as_deref(), Some("0.0043998 XLM"));
        assert_eq!(report.sequence_number, Some(19_108_253_665_329_165));

        assert_eq!(report.result_code.as_deref(), Some("TxSuccess"));
        assert_eq!(report.result_fee_charged, Some(11_619));
        assert_eq!(
            report.result_meta_summary.as_deref(),
            Some("Meta version: \"V4\"")
        );

        assert!(report.has_envelope_xdr);
        assert!(report.has_result_xdr);
        assert!(report.has_result_meta_xdr);

        assert_eq!(report.operations.len(), 1);
        assert_eq!(report.operations[0].operation_type, "InvokeHostFunction");

        let operation_detail = report.operations[0].operation_detail.as_deref().unwrap();

        assert!(operation_detail.contains("Function: mint"));
        assert!(operation_detail.contains("U64(100)"));
        assert!(
            operation_detail.contains("GC7GNU4JKEFF6RYD2T7VXOYICHZ74XUQ6UGIF7JQUWX72LCJWE6SOPLT")
        );

        assert_eq!(report.diagnostic_events.len(), 21);
        assert_eq!(report.transaction_events.len(), 2);
        assert_eq!(report.contract_events.len(), 0);
    }
    #[test]
    fn format_scval_formats_128_bit_values() {
        let max_u128 = stellar_xdr::UInt128Parts {
            hi: u64::MAX,
            lo: u64::MAX,
        };

        let max_i128 = stellar_xdr::Int128Parts {
            hi: i64::MAX,
            lo: u64::MAX,
        };

        let minus_one = stellar_xdr::Int128Parts {
            hi: -1,
            lo: u64::MAX,
        };

        assert_eq!(
            format_scval(&stellar_xdr::ScVal::U128(max_u128)),
            "U128(340282366920938463463374607431768211455)"
        );

        assert_eq!(
            format_scval(&stellar_xdr::ScVal::I128(max_i128)),
            "I128(170141183460469231731687303715884105727)"
        );

        assert_eq!(
            format_scval(&stellar_xdr::ScVal::I128(minus_one)),
            "I128(-1)"
        );
    }

    #[test]
    fn format_scval_formats_256_bit_values() {
        let max_u256 = stellar_xdr::UInt256Parts {
            hi_hi: u64::MAX,
            hi_lo: u64::MAX,
            lo_hi: u64::MAX,
            lo_lo: u64::MAX,
        };

        assert_eq!(
            format_scval(&stellar_xdr::ScVal::U256(max_u256)),
            "U256(115792089237316195423570985008687907853269984665640564039457584007913129639935)"
        );
    }
    #[test]
    fn format_scval_formats_negative_i256() {
        let minus_one = stellar_xdr::Int256Parts {
            hi_hi: -1,
            hi_lo: u64::MAX,
            lo_hi: u64::MAX,
            lo_lo: u64::MAX,
        };

        assert_eq!(
            format_scval(&stellar_xdr::ScVal::I256(minus_one)),
            "I256(-1)"
        );
    }
    #[test]
    fn inspect_invalid_envelope_xdr_returns_decode_error() {
        let tx = TransactionResult {
            status: "SUCCESS".to_string(),
            tx_hash: "test-hash".to_string(),
            latest_ledger: 1,
            oldest_ledger: 1,
            ledger: Some(1),
            created_at: None,
            application_order: None,
            fee_bump: None,
            envelope_xdr: Some("not-valid-base64".to_string()),
            result_xdr: None,
            result_meta_xdr: None,
            diagnostic_events_xdr: None,
            events: None,
        };

        let report = inspect_transaction(&tx);

        assert_eq!(report.operations.len(), 1);
        assert_eq!(report.operations[0].operation_type, "DecodeError");

        assert!(
            report.operations[0]
                .operation_detail
                .as_deref()
                .unwrap()
                .contains("Failed to decode Base64 XDR")
        );
    }
    #[test]
    fn inspect_invalid_result_xdr_returns_decode_error() {
        let tx = TransactionResult {
            status: "SUCCESS".to_string(),
            tx_hash: "test-hash".to_string(),
            latest_ledger: 1,
            oldest_ledger: 1,
            ledger: Some(1),
            created_at: None,
            application_order: None,
            fee_bump: None,
            envelope_xdr: None,
            result_xdr: Some("not-valid-base64".to_string()),
            result_meta_xdr: None,
            diagnostic_events_xdr: None,
            events: None,
        };

        let report = inspect_transaction(&tx);

        assert!(
            report
                .result_code
                .as_deref()
                .unwrap()
                .contains("Result decode failed")
        );

        assert_eq!(report.result_fee_charged, None);
    }
    #[test]
    fn inspect_invalid_metadata_xdr_returns_decode_error() {
        let tx = TransactionResult {
            status: "SUCCESS".to_string(),
            tx_hash: "test-hash".to_string(),
            latest_ledger: 1,
            oldest_ledger: 1,
            ledger: Some(1),
            created_at: None,
            application_order: None,
            fee_bump: None,
            envelope_xdr: None,
            result_xdr: None,
            result_meta_xdr: Some("not-valid-base64".to_string()),
            diagnostic_events_xdr: None,
            events: None,
        };

        let report = inspect_transaction(&tx);

        assert!(
            report
                .result_meta_summary
                .as_deref()
                .unwrap()
                .contains("Metadata decode failed")
        );
    }
    #[test]
    fn inspect_invalid_diagnostic_event_returns_decode_error() {
        let tx = TransactionResult {
            status: "SUCCESS".to_string(),
            tx_hash: "test-hash".to_string(),
            latest_ledger: 1,
            oldest_ledger: 1,
            ledger: Some(1),
            created_at: None,
            application_order: None,
            fee_bump: None,
            envelope_xdr: None,
            result_xdr: None,
            result_meta_xdr: None,
            diagnostic_events_xdr: Some(vec!["not-valid-base64".to_string()]),
            events: None,
        };

        let report = inspect_transaction(&tx);

        assert_eq!(report.diagnostic_events.len(), 1);
        assert!(report.diagnostic_events[0].contains("invalid Base64"));
    }
    #[test]
    fn inspect_invalid_transaction_event_returns_decode_error() {
        let tx = TransactionResult {
            status: "SUCCESS".to_string(),
            tx_hash: "test-hash".to_string(),
            latest_ledger: 1,
            oldest_ledger: 1,
            ledger: Some(1),
            created_at: None,
            application_order: None,
            fee_bump: None,
            envelope_xdr: None,
            result_xdr: None,
            result_meta_xdr: None,
            diagnostic_events_xdr: None,
            events: Some(crate::models::TransactionEvents {
                transaction_events_xdr: Some(vec!["not-valid-base64".to_string()]),
                contract_events_xdr: None,
            }),
        };

        let report = inspect_transaction(&tx);

        assert_eq!(report.transaction_events.len(), 1);
        assert!(report.transaction_events[0].contains("invalid Base64"));
    }
}
