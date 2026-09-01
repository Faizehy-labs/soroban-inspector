mod inspector;
mod models;
mod rpc;

use clap::{Parser, Subcommand};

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
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inspect { hash } => {
            match rpc::get_transaction(&hash) {
                Ok(response) => {
                    let report = inspector::inspect_transaction(&response);

                    println!("Soroban Transaction Inspector");
                    println!("----------------------------------------");
                    println!("Status:          {}", report.status);
                    println!("Transaction:     {}", report.transaction_hash);

                    match report.ledger {
                        Some(ledger) => println!("Ledger:          {}", ledger),
                        None => println!("Ledger:          N/A"),
                    }

                    match report.application_order {
                        Some(application) => println!("Application:     {}", application),
                        None => println!("Application:     N/A"),
                    }

                    match report.fee_bump {
                        Some(fee_bump) => println!("Fee bump:        {}", fee_bump),
                        None => println!("Fee bump:        N/A"),
                    }

                    match report.created_at {
                        Some(created_at) => println!("Created at:      {}", created_at),
                        None => println!("Created at:      N/A"),
                    }

                    match report.operation_count {
                        Some(count) => println!("Operations:      {}", count),
                        None => println!("Operations:      N/A"),
                    }

                    match report.operation_type {
                        Some(operation_type) => {
                            println!("Operation type:  {}", operation_type)
                        }
                        None => println!("Operation type:  N/A"),
                    }
match report.source_account {
    Some(source_account) => println!("Source account:  {}", source_account),
    None => println!("Source account:  N/A"),
}

match report.fee {
    Some(fee) => println!("Fee:             {}", fee),
    None => println!("Fee:             N/A"),
}

match report.sequence_number {
    Some(sequence_number) => println!("Sequence number: {}", sequence_number),
    None => println!("Sequence number: N/A"),
}
match report.operation_detail {
    Some(operation_detail) => {
        println!("Operation detail: {}", operation_detail)
    }
    None => println!("Operation detail: N/A"),
}

                    println!();
                    println!("Network");
                    println!("----------------------------------------");
                    println!("Latest ledger:   {}", report.latest_ledger);
                    println!("Oldest ledger:   {}", report.oldest_ledger);

                    println!();
                    println!("XDR");
                    println!(
                        "  Envelope:      {}",
                        if report.has_envelope_xdr {
                            "OK"
                        } else {
                            "MISSING"
                        }
                    );
                    println!(
                        "  Result:        {}",
                        if report.has_result_xdr {
                            "OK"
                        } else {
                            "MISSING"
                        }
                    );
                    println!(
                        "  Metadata:      {}",
                        if report.has_result_meta_xdr {
                            "OK"
                        } else {
                            "MISSING"
                        }
                    );
                }
                Err(error) => {
                    eprintln!("Error: {error:#}");
                }
            }
        }
    }
}
         