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
            println!("{response:#?}");
        }
        Err(error) => {
            eprintln!("Error: {error:#}");
        }
    }
}
    }
}
