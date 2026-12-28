//! `config …`: inspect the configuration.

use super::Context;
use crate::cli::{Cli, ConfigCommand};
use crate::config;

pub fn execute(cli: &Cli, command: &ConfigCommand) -> anyhow::Result<()> {
    match command {
        ConfigCommand::Show { example: true } => print!("{}", config::EXAMPLE),
        ConfigCommand::Show { example: false } => {
            print!("{}", Context::open(cli)?.config.to_toml())
        }
    }
    Ok(())
}
