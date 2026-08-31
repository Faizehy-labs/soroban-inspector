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
                    println!("────────────────────────────────────");
                    println!("Status:          {}", report.status);
                    println!("Transaction:     {}", report.transaction_hash);
                    println!("Ledger:          {:?}", report.ledger);
                    println!("Application:     {:?}", report.application_order);
                    println!("Fee bump:        {:?}", report.fee_bump);
                    println!();
                    println!("XDR");
                    println!(
                        "  Envelope:      {}",
                        if report.has_envelope_xdr { "✓" } else { "✗" }
                    );
                    println!(
                        "  Result:        {}",
                        if report.has_result_xdr { "✓" } else { "✗" }
                    );
                    println!(
                        "  Metadata:      {}",
                        if report.has_result_meta_xdr {
                            "✓"
                        } else {
                            "✗"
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
