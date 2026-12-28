//! Shared setup of library commands.

use std::path::PathBuf;

use crate::cli::{Cli, ScopeArgs};
use crate::config::Config;
use crate::library::Library;
use crate::logging;

/// What library commands need: library, validated config, logging set up.
pub struct Context {
    pub library: Library,
    pub config: Config,
}

impl Context {
    /// Open the library from the start dir.
    pub fn open(cli: &Cli) -> anyhow::Result<Self> {
        let library = Library::discover(&cli.start_dir())?;
        let config = Config::load(&library.config_path())?;
        logging::init(cli.verbosity.filter(), &config.log.level)?;
        tracing::debug!(root = %library.root().display(), "library opened");
        Ok(Self { library, config })
    }

    /// Resolve scopes to root-relative paths; rejects paths outside the library.
    pub fn resolve_scopes(&self, args: &ScopeArgs) -> anyhow::Result<Vec<PathBuf>> {
        let scopes = args
            .paths
            .iter()
            .map(|path| self.library.resolve(path))
            .collect::<Result<Vec<_>, _>>()?;
        tracing::debug!(?scopes, "scopes resolved");
        Ok(scopes)
    }
}
