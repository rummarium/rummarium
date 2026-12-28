//! `run`: HTTP server, watcher and initial index in one process.

use anyhow::bail;

use super::Context;
use crate::cli::Cli;

pub fn execute(cli: &Cli) -> anyhow::Result<()> {
    Context::open(cli)?;
    bail!("`run` is not implemented yet")
}
