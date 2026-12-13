use clap::Parser;

mod cli;
mod config;
mod csv_importer;
mod error;
mod journal;

/// Default Result type using RsledgerError
type Result<T> = std::result::Result<T, crate::error::RsledgerError>;

fn main() {
    let args = cli::args::Args::parse();
    let config = config::Config::load();
    if let Err(e) = cli::commands::dispatch(
        args,
        config,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout(),
    ) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
