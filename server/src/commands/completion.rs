//! `completion`: print a shell completion script; needs no library.

use clap::CommandFactory;
use clap_complete::Shell;

use crate::cli::Cli;

pub fn execute(shell: Shell) -> anyhow::Result<()> {
    clap_complete::generate(
        shell,
        &mut Cli::command(),
        "rummarium",
        &mut std::io::stdout(),
    );
    Ok(())
}
