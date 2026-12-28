//! `auth …`: passphrase handling; needs no library.

use anyhow::bail;

use crate::cli::AuthCommand;

pub fn execute(command: &AuthCommand) -> anyhow::Result<()> {
    match command {
        AuthCommand::Hash => bail!("`auth hash` is not implemented yet"),
    }
}
