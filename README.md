# soroban-inspector

A command-line diagnostics tool for [Stellar Soroban](https://soroban.stellar.org/) transactions.

`soroban-inspector` takes a Stellar transaction hash and decodes the raw XDR returned by Soroban RPC into a readable developer report, including contract calls, arguments, fees, diagnostic events, contract events, and transaction results.

It also provides transaction listing with ledger filtering and cursor-based pagination.

## Features

* Decode transaction envelopes, including `Tx`, `TxV0`, and fee-bump transactions
* Inspect `InvokeHostFunction` operations
* Resolve contract addresses, invoked function names, and arguments
* Recursively format Soroban `ScVal` values, including `Vec` and `Map`
* Format account and contract addresses using Stellar strkeys
* Decode diagnostic events, transaction events, and contract events
* Report transaction and result fees in stroops, with transaction fees also shown in XLM
* Surface XDR decoding failures instead of silently ignoring malformed data
* List transactions starting from a specific ledger
* Cursor-based transaction pagination
* Configurable page size from 1 to 200 transactions
* Human-readable output
* JSON output for transaction inspection
* Automated unit and integration tests using real transaction fixtures

## Installation

Requires Rust 1.85+.

Clone the repository:

```bash
git clone https://github.com/Faizehy-labs/soroban-inspector.git
cd soroban-inspector
```

Build the project:

```bash
cargo build --release
```

The compiled binary will be available at:

```text
target/release/soroban-inspector
```

## Usage

### Inspect a transaction

```bash
soroban-inspector inspect <TRANSACTION_HASH>
```

Example:

```bash
soroban-inspector inspect 6f29aecbae2c0b31fa9bf480d46dae7bb57dba4ef0442f32ed76694752c9caeb
```

### JSON output

Use `--json` to produce a machine-readable report:

```bash
soroban-inspector inspect <TRANSACTION_HASH> --json
```

### List transactions

Start from a ledger:

```bash
soroban-inspector list --ledger <LEDGER_NUMBER>
```

Specify the page size:

```bash
soroban-inspector list --ledger <LEDGER_NUMBER> --limit 5
```

The `--limit` value must be between **1 and 200**.

### Cursor pagination

A `list` response may include a `Next cursor` value:

```text
Next cursor: 19108309499924481
```

Pass that cursor to retrieve the next page:

```bash
soroban-inspector list --cursor "19108309499924481" --limit 5
```

`--ledger` and `--cursor` are mutually exclusive, and one of them must be provided.

## Example output

```text
Soroban Transaction Inspector
----------------------------------------

Transaction
  Hash:      6f29aecbae2c0b31fa9bf480d46dae7bb57dba4ef0442f32ed76694752c9caeb
  Status:    SUCCESS
  Ledger:    4449000
  Created:   2026-09-01 13:16:27 UTC

Execution
  Contract: C...
  Function: mint

Arguments
  1. Address: G...
  2. I128: 1000000000

Fees
  Transaction fee: 100000 stroops (0.0100000 XLM)
  Result fee:      95000 stroops

Diagnostics
  Diagnostic events: 3

Events
  Transaction events: 1
  Contract events:    2

Result
  txSUCCESS
```

## Network

By default, `soroban-inspector` queries the Stellar Testnet Soroban RPC endpoint:

```text
https://soroban-testnet.stellar.org
```

The RPC endpoint can be overridden with the `SOROBAN_RPC_URL` environment variable.

PowerShell:

```powershell
$env:SOROBAN_RPC_URL="https://your-rpc-endpoint"
```

Command Prompt:

```cmd
set SOROBAN_RPC_URL=https://your-rpc-endpoint
```

## Development

Build the project:

```bash
cargo build
```

Run the test suite:

```bash
cargo test
```

Format the code:

```bash
cargo fmt
```

Run Clippy:

```bash
cargo clippy
```

The project includes unit tests for XDR and `ScVal` formatting, as well as CLI integration tests covering inspection, listing, pagination, RPC errors, and argument validation.

A real transaction fixture is included under:

```text
fixtures/successful-mint.json
```

## Roadmap

* `--network` flag for convenient switching between Testnet, Mainnet, and Futurenet
* Additional transaction and operation types
* More detailed failure diagnostics and result interpretation
* Expanded fixture coverage for different Soroban transaction patterns
* Additional JSON output support for transaction listing
* Improved output formatting for complex contract interactions

## Contributing

Contributions are welcome.

Before submitting a change:

1. Run `cargo fmt`
2. Run `cargo test`
3. Run `cargo clippy`
4. Make sure new behavior has appropriate test coverage
5. Keep changes focused and consistent with the existing codebase

Bug reports, feature requests, and improvements are welcome through GitHub issues and pull requests.

## License

This project is licensed under the [MIT License](LICENSE).

Copyright © 2026 Faizehy-labs.
