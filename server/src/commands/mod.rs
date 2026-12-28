//! Subcommands. `execute` dispatches; each command sets up only what it needs.
//! One file per command group, each with its own `execute`.

mod auth;
mod catalog;
mod completion;
mod config;
mod context;
mod init;
mod run;
mod server;

use crate::cli::{Cli, Command};
use context::Context;

/// Run the parsed command.
pub fn execute(cli: Cli) -> anyhow::Result<()> {
    match &cli.command {
        Command::Init => init::execute(&cli),
        Command::Run => run::execute(&cli),
        Command::Server { command } => server::execute(&cli, command),
        Command::Catalog { command } => catalog::execute(&cli, command),
        Command::Config { command } => config::execute(&cli, command),
        Command::Auth { command } => auth::execute(command),
        Command::Completion { shell } => completion::execute(*shell),
    }
}
