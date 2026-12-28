//! `init`: make the start dir a library.

use anyhow::Context as _;

use crate::cli::Cli;
use crate::library::{InitOutcome, Library};

/// Create the library and report where, as an absolute path.
pub fn execute(cli: &Cli) -> anyhow::Result<()> {
    let dir = cli.start_dir();
    let outcome = Library::init(&dir)?;
    let root = dir
        .canonicalize()
        .with_context(|| format!("cannot access {}", dir.display()))?;
    match outcome {
        InitOutcome::Created => println!("Created library in {}", root.display()),
        InitOutcome::ConfigRestored => println!(
            "Library {} existed without config; wrote the example config",
            root.display()
        ),
    }
    Ok(())
}
