mod inspector;
mod models;
mod rpc;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

use rpc::Network;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum NetworkArg {
    Testnet,
    Mainnet,
}

impl From<NetworkArg> for Network {
    fn from(network: NetworkArg) -> Self {
        match network {
            NetworkArg::Testnet => Network::Testnet,
            NetworkArg::Mainnet => Network::Mainnet,
        }
    }
}

#[derive(Parser)]
#[command(name = "soroban-inspector")]
#[command(about = "Developer diagnostics for Stellar Soroban")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect a Stellar transaction
    Inspect {
        /// Transaction hash to inspect
        hash: String,

        /// Output the report in JSON format
        #[arg(long)]
        json: bool,

        /// Stellar network to query
        #[arg(long, value_enum, default_value_t = NetworkArg::Testnet)]
        network: NetworkArg,
    },

    /// List recent Stellar transactions
    /// List recent Stellar transactions
    List {
        /// Starting ledger
        #[arg(long, conflicts_with = "cursor", required_unless_present = "cursor")]
        ledger: Option<u64>,

        /// Maximum number of transactions to return
        #[arg(
        long,
        default_value_t = 10,
        value_parser = clap::value_parser!(u32).range(1..=200)
    )]
        limit: u32,

        /// Pagination cursor from a previous response
        #[arg(long, conflicts_with = "ledger", required_unless_present = "ledger")]
        cursor: Option<String>,

        /// Output the result in JSON format
        #[arg(long)]
        json: bool,

        /// Stellar network to query
        #[arg(long, value_enum, default_value_t = NetworkArg::Testnet)]
        network: NetworkArg,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inspect {
            hash,
            json,
            network,
        } => {
            let rpc = rpc::RpcClient::new(network.into());

            match rpc.get_transaction(&hash) {
                Ok(response) => {
                    let report = inspector::inspect_transaction(&response);

                    if json {
                        match serde_json::to_string_pretty(&report) {
                            Ok(json_output) => println!("{}", json_output),
                            Err(err) => eprintln!("Error serializing report to JSON: {err}"),
                        }
                    } else {
                        println!("Soroban Transaction Inspector");
                        println!("----------------------------------------");
                        println!();
                        println!("Transaction");
                        println!("  Hash:      {}", report.transaction_hash);
                        println!("  Status:    {}", report.status);

                        match report.ledger {
                            Some(ledger) => println!("  Ledger:    {}", ledger),
                            None => println!("  Ledger:    N/A"),
                        }

                        match report.created_at {
                            Some(ref created_at) => println!("  Created:   {}", created_at),
                            None => println!("  Created:   N/A"),
                        }

                        if !report.operations.is_empty() {
                            println!();
                            println!("Execution");

                            for operation in &report.operations {
                                if let Some(contract) = &operation.contract {
                                    println!("  Contract: {}", contract);
                                }

                                if let Some(function) = &operation.function {
                                    println!("  Function: {}", function);
                                }

                                if !operation.arguments.is_empty() {
                                    println!();
                                    println!("Arguments");

                                    for (index, argument) in operation.arguments.iter().enumerate()
                                    {
                                        println!("  {}. {}", index + 1, argument);
                                    }
                                }
                            }
                        }

                        println!();
                        println!("Fees");

                        match report.fee {
                            Some(fee) => println!(
                                "  Transaction fee: {} stroops ({})",
                                fee,
                                report.fee_xlm.as_deref().unwrap_or("")
                            ),
                            None => println!("  Transaction fee: N/A"),
                        }

                        match report.result_fee_charged {
                            Some(fee) => println!("  Result fee:      {} stroops", fee),
                            None => println!("  Result fee:      N/A"),
                        }

                        println!();
                        println!("Diagnostics");
                        println!("  Diagnostic events: {}", report.diagnostic_events.len());

                        println!();
                        println!("Events");
                        println!("  Transaction events: {}", report.transaction_events.len());
                        println!("  Contract events:    {}", report.contract_events.len());

                        println!();
                        println!("Result");

                        match report.result_code {
                            Some(ref code) => println!("  {}", code),
                            None => println!("  N/A"),
                        }

                        if let Some(ref summary) = report.result_meta_summary {
                            println!("  Metadata: {}", summary);
                        }
                    }
                }

                Err(error) => {
                    anyhow::bail!("{error:#}");
                }
            }
        }

        Commands::List {
            ledger,
            limit,
            cursor,
            json,
            network,
        } => {
            let rpc = rpc::RpcClient::new(network.into());

            match rpc.get_transactions(ledger, limit, cursor) {
                Ok(response) => {
                    if json {
                        match serde_json::to_string_pretty(&response) {
                            Ok(json_output) => println!("{}", json_output),
                            Err(err) => eprintln!("Error serializing result to JSON: {err}"),
                        }
                    } else {
                        println!("Soroban Transaction Inspector");
                    println!("----------------------------------------");
                    println!("Network Ledgers");
                    println!("  Latest ledger:  {}", response.latest_ledger);
                    println!("  Oldest ledger: {}", response.oldest_ledger);
                    println!();

                    if response.transactions.is_empty() {
                        match ledger {
                            Some(ledger) => {
                                println!("No transactions found for ledger filter: {}", ledger);
                            }
                            None => {
                                println!("No transactions found.");
                            }
                        }
                    } else {
                        println!("Transactions ({})", response.transactions.len());
                        println!("----------------------------------------");

                        for (index, tx) in response.transactions.iter().enumerate() {
                            println!("  {}. Hash:   {}", index + 1, tx.tx_hash);
                            println!("     Status: {}", tx.status);

                            if let Some(l) = tx.ledger {
                                println!("     Ledger: {}", l);
                            }

                            if let Some(order) = tx.application_order {
                                println!("     Application order: {}", order);
                            }

                            if let Some(created_at) = tx.created_at {
                                match chrono::DateTime::from_timestamp(created_at as i64, 0) {
                                    Some(timestamp) => {
                                        println!(
                                            "     Created: {}",
                                            timestamp.format("%Y-%m-%d %H:%M:%S UTC")
                                        );
                                    }
                                    None => println!("     Created: N/A"),
                                }
                            }

                            if let Some(fee_bump) = tx.fee_bump {
                                println!("     Fee bump: {}", if fee_bump { "Yes" } else { "No" });
                            }

                            println!();
                        }
                    }

                    if let Some(cursor) = response.cursor.as_deref() {
                        println!();
                        println!("Next cursor: {}", cursor);
                    }

                    println!(
                        "Tip: Run `soroban-inspector inspect <HASH>` to analyze any transaction."
                    );
                    }
                }

                Err(error) => {
                    anyhow::bail!("{error:#}");
                }
            }
        }
    }

    Ok(())
}
