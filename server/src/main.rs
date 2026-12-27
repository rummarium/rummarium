use std::process::ExitCode;

use clap::Parser;
use rummarium::cli::Cli;

// parse CLI, run command; on error print it and exit with 1
fn main() -> ExitCode {
    let cli = Cli::parse();
    match rummarium::commands::execute(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            // `{:#}`: whole context chain on one line
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
