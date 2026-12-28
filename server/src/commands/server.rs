//! `server …`: HTTP server only.

use anyhow::bail;

use super::Context;
use crate::cli::{Cli, ServerCommand};

pub fn execute(cli: &Cli, command: &ServerCommand) -> anyhow::Result<()> {
    match command {
        ServerCommand::Run => {
            Context::open(cli)?;
            bail!("`server run` is not implemented yet")
        }
    }
}
