//! Command-line interface. Doc comments on the types double as `--help` text.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// Browse a private media collection.
///
/// The library is the nearest directory containing `.rummarium/`, searched upwards
/// from the current directory. Create one with `rummarium init`.
#[derive(Debug, Parser)]
#[command(name = "rummarium", version)]
pub struct Cli {
    /// Run as if started in DIR.
    #[arg(short = 'C', long, global = true, value_name = "DIR")]
    pub directory: Option<PathBuf>,

    #[command(flatten)]
    pub verbosity: Verbosity,

    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    /// Start dir for library discovery and relative paths.
    pub fn start_dir(&self) -> PathBuf {
        self.directory.clone().unwrap_or_else(|| ".".into())
    }
}

#[derive(Debug, Args)]
pub struct Verbosity {
    /// More log output: -v debug, -vv trace. Overrides RUST_LOG and config.
    #[arg(short, long, global = true, action = clap::ArgAction::Count, conflicts_with = "quiet")]
    verbose: u8,

    /// Less log output: -q warnings, -qq errors only. Overrides RUST_LOG and config.
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    quiet: u8,
}

impl Verbosity {
    /// Log filter from -v/-q, `None` if neither given.
    /// -v only raises our crate's level, keeping dependencies quiet.
    pub fn filter(&self) -> Option<&'static str> {
        match (self.verbose, self.quiet) {
            (0, 0) => None,
            (1, _) => Some("info,rummarium=debug"),
            (2.., _) => Some("debug,rummarium=trace"),
            (_, 1) => Some("warn"),
            (_, 2..) => Some("error"),
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Make the current directory a library, with an example config.
    Init,

    /// Serve the library over HTTP, watch and index it.
    Run,

    /// HTTP server only.
    Server {
        #[command(subcommand)]
        command: ServerCommand,
    },

    /// Manage the catalog, the rebuildable index of media items.
    Catalog {
        #[command(subcommand)]
        command: CatalogCommand,
    },

    /// Inspect the configuration.
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },

    /// Authentication.
    Auth {
        #[command(subcommand)]
        command: AuthCommand,
    },

    /// Print a shell completion script.
    Completion {
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    /// Start the HTTP server without watcher or indexing.
    Run,
}

#[derive(Debug, Subcommand)]
pub enum CatalogCommand {
    /// Index the given paths once; works while a server is running.
    Index(ScopeArgs),

    /// Watch the given paths and keep the catalog in sync.
    Watch(ScopeArgs),

    /// Walk the given paths and print the media items found, per directory.
    List(ScopeArgs),
}

#[derive(Debug, Args)]
pub struct ScopeArgs {
    /// Paths inside the library, relative to the current directory.
    #[arg(default_value = ".")]
    pub paths: Vec<PathBuf>,
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    /// Validate the config and print it with all defaults filled in.
    Show {
        /// Print the commented example config instead; needs no library.
        #[arg(long)]
        example: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum AuthCommand {
    /// Prompt for a passphrase and print its hash for the config.
    Hash,
}
