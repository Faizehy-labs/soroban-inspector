use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::thread;
fn start_fake_rpc_server(response_body: &'static str) -> String {
    start_fake_rpc_server_with_status(200, response_body)
}

fn start_fake_rpc_server_with_status(status_code: u16, response_body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("failed to bind test server");

    let address = listener
        .local_addr()
        .expect("failed to get test server address");

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("failed to accept RPC connection");

        let mut request = [0; 4096];
        let _ = stream.read(&mut request);

        let status_text = match status_code {
            200 => "OK",
            500 => "Internal Server Error",
            _ => "Error",
        };

        let response = format!(
            "HTTP/1.1 {} {}\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            status_code,
            status_text,
            response_body.len(),
            response_body
        );

        stream
            .write_all(response.as_bytes())
            .expect("failed to write RPC response");
    });

    format!("http://{}", address)
}
fn start_fake_rpc_server_assert_limit(response_body: &'static str, expected_limit: u32) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("failed to bind test server");

    let address = listener
        .local_addr()
        .expect("failed to get test server address");

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("failed to accept RPC connection");

        let mut request = Vec::new();
        let mut buffer = [0; 4096];

        loop {
            let bytes_read = stream
                .read(&mut buffer)
                .expect("failed to read RPC request");

            if bytes_read == 0 {
                break;
            }

            request.extend_from_slice(&buffer[..bytes_read]);

            if request.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }

        let request_text = String::from_utf8_lossy(&request);

        let body = request_text
            .split("\r\n\r\n")
            .nth(1)
            .expect("RPC request did not contain a body");

        let request_json: serde_json::Value =
            serde_json::from_str(body).expect("RPC request body was not valid JSON");

        assert_eq!(
            request_json["params"]["pagination"]["limit"],
            expected_limit
        );

        let response = format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            response_body.len(),
            response_body
        );

        stream
            .write_all(response.as_bytes())
            .expect("failed to write RPC response");
    });

    format!("http://{}", address)
}
#[test]
fn cli_help_works() {
    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .arg("--help")
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("Developer diagnostics for Stellar Soroban"));
    assert!(stdout.contains("inspect"));
    assert!(stdout.contains("list"));
}

#[test]
fn cli_inspect_success_works() {
    let rpc_response = include_str!("../fixtures/successful-mint.json");

    let rpc_url = start_fake_rpc_server(rpc_response);

    let hash = "6f29aecbae2c0b31fa9bf480d46dae7bb57dba4ef0442f32ed76694752c9caeb";

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["inspect", hash])
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("Status:    SUCCESS"));
    assert!(stdout.contains("Function: mint"));
    assert!(stdout.contains("U64(100)"));
    assert!(stdout.contains("TxSuccess"));
}
#[test]
fn cli_inspect_json_works() {
    let rpc_response = include_str!("../fixtures/successful-mint.json");

    let rpc_url = start_fake_rpc_server(rpc_response);

    let hash = "6f29aecbae2c0b31fa9bf480d46dae7bb57dba4ef0442f32ed76694752c9caeb";

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["inspect", hash, "--json"])
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    let report: serde_json::Value =
        serde_json::from_str(&stdout).expect("CLI output was not valid JSON");

    assert_eq!(report["transaction_hash"], hash);
    assert_eq!(report["status"], "SUCCESS");
    assert_eq!(report["fee"], 43998);
    assert_eq!(report["operations"][0]["function"], "mint");
}
#[test]
fn cli_inspect_rpc_error_fails() {
    let rpc_response = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "error": {
            "code": -32602,
            "message": "Invalid transaction hash"
        }
    }"#;

    let rpc_url = start_fake_rpc_server_with_status(500, rpc_response);

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["inspect", "invalid-hash"])
        .output()
        .expect("failed to execute CLI");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("Stellar RPC returned HTTP 500"));
}
#[test]
fn cli_list_limit_is_sent_to_rpc() {
    let rpc_response = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "transactions": [
                {
                    "status": "SUCCESS",
                    "txHash": "hash-1",
                    "ledger": 4449000
                },
                {
                    "status": "SUCCESS",
                    "txHash": "hash-2",
                    "ledger": 4449000
                },
                {
                    "status": "FAILED",
                    "txHash": "hash-3",
                    "ledger": 4449000
                },
                {
                    "status": "SUCCESS",
                    "txHash": "hash-4",
                    "ledger": 4449000
                },
                {
                    "status": "SUCCESS",
                    "txHash": "hash-5",
                    "ledger": 4449000
                }
            ],
            "latestLedger": 4468261,
            "oldestLedger": 4347302
        }
    }"#;

    let rpc_url = start_fake_rpc_server_assert_limit(rpc_response, 5);

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["list", "--ledger", "4449000", "--limit", "5"])
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("Transactions (5)"));
    assert!(stdout.contains("hash-1"));
    assert!(stdout.contains("hash-5"));
}
#[test]
fn cli_list_displays_next_cursor() {
    let rpc_response = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "transactions": [],
            "latestLedger": 4468261,
            "oldestLedger": 4347302,
            "cursor": "cursor-123"
        }
    }"#;

    let rpc_url = start_fake_rpc_server(rpc_response);

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["list", "--ledger", "4449000", "--limit", "5"])
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("Next cursor: cursor-123"));
}
#[test]
fn cli_list_cursor_is_sent_to_rpc() {
    let rpc_response = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "transactions": [],
            "latestLedger": 4468261,
            "oldestLedger": 4347302
        }
    }"#;

    let listener = TcpListener::bind("127.0.0.1:0").expect("failed to bind test server");

    let address = listener
        .local_addr()
        .expect("failed to get test server address");

    let expected_cursor = "cursor-123";

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("failed to accept RPC connection");

        let mut request = Vec::new();
        let mut buffer = [0; 4096];

        loop {
            let bytes_read = stream
                .read(&mut buffer)
                .expect("failed to read RPC request");

            if bytes_read == 0 {
                break;
            }

            request.extend_from_slice(&buffer[..bytes_read]);

            if request.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }

        let request_text = String::from_utf8_lossy(&request);

        let body = request_text
            .split("\r\n\r\n")
            .nth(1)
            .expect("RPC request did not contain a body");

        let request_json: serde_json::Value =
            serde_json::from_str(body).expect("RPC request body was not valid JSON");

        assert_eq!(
            request_json["params"]["pagination"]["cursor"],
            expected_cursor
        );

        assert!(
            request_json["params"].get("startLedger").is_none(),
            "startLedger should not be sent when using a cursor"
        );

        let response = format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            rpc_response.len(),
            rpc_response
        );

        stream
            .write_all(response.as_bytes())
            .expect("failed to write RPC response");
    });

    let rpc_url = format!("http://{}", address);

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["list", "--cursor", expected_cursor, "--limit", "5"])
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());
}
#[test]
fn cli_list_rejects_invalid_limit() {
    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .args(["list", "--ledger", "4449000", "--limit", "201"])
        .output()
        .expect("failed to run CLI");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("201 is not in 1..=200"));
}
#[test]
fn cli_list_requires_ledger_or_cursor() {
    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .args(["list", "--limit", "5"])
        .output()
        .expect("failed to run CLI");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("--ledger"));
    assert!(stderr.contains("--cursor"));
}
#[test]
fn cli_list_rejects_ledger_and_cursor_together() {
    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .args([
            "list",
            "--ledger",
            "4449000",
            "--cursor",
            "19108309499924481",
            "--limit",
            "5",
        ])
        .output()
        .expect("failed to run CLI");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("cannot be used with"));
    assert!(stderr.contains("--cursor"));
}
#[test]
fn cli_accepts_network_option() {
    let rpc_response = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "transactions": [],
            "latestLedger": 4468261,
            "oldestLedger": 4347302
        }
    }"#;

    let rpc_url = start_fake_rpc_server(rpc_response);

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["list", "--ledger", "4449000", "--network", "mainnet"])
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("No transactions found for ledger filter: 4449000"));
}

#[test]
fn cli_list_json_works() {
    let rpc_response = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "transactions": [
                {
                    "status": "SUCCESS",
                    "txHash": "hash-1",
                    "ledger": 4449000
                }
            ],
            "latestLedger": 4468261,
            "oldestLedger": 4347302,
            "cursor": "next-cursor-123"
        }
    }"#;

    let rpc_url = start_fake_rpc_server(rpc_response);

    let output = Command::new(env!("CARGO_BIN_EXE_soroban-inspector"))
        .env("SOROBAN_RPC_URL", rpc_url)
        .args(["list", "--ledger", "4449000", "--json"])
        .output()
        .expect("failed to execute CLI");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    let report: serde_json::Value =
        serde_json::from_str(&stdout).expect("CLI output was not valid JSON");

    assert_eq!(report["latestLedger"], 4468261);
    assert_eq!(report["oldestLedger"], 4347302);
    assert_eq!(report["cursor"], "next-cursor-123");
    assert_eq!(report["transactions"][0]["txHash"], "hash-1");
    assert_eq!(report["transactions"][0]["status"], "SUCCESS");
}
