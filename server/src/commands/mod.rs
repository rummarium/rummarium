//! Subcommands. `execute` dispatches; each command sets up only what it needs.

use std::path::PathBuf;

use anyhow::bail;
use clap::CommandFactory;

use crate::cli::{
    AuthCommand, CatalogCommand, Cli, Command, ConfigCommand, ScopeArgs, ServerCommand,
};
use crate::config::{self, Config};
use crate::library::{InitOutcome, Library};
use crate::logging;

/// Run the parsed command.
pub fn execute(cli: Cli) -> anyhow::Result<()> {
    match &cli.command {
        Command::Init => init(&cli),
        Command::Run => {
            Context::open(&cli)?;
            bail!("`run` is not implemented yet")
        }
        Command::Server {
            command: ServerCommand::Run,
        } => {
            Context::open(&cli)?;
            bail!("`server run` is not implemented yet")
        }
        Command::Catalog { command } => {
            let ctx = Context::open(&cli)?;
            match command {
                CatalogCommand::Index(args) => {
                    ctx.resolve_scopes(args)?;
                    bail!("`catalog index` is not implemented yet")
                }
                CatalogCommand::Watch(args) => {
                    ctx.resolve_scopes(args)?;
                    bail!("`catalog watch` is not implemented yet")
                }
            }
        }
        Command::Config {
            command: ConfigCommand::Show { example },
        } => {
            if *example {
                print!("{}", config::EXAMPLE);
            } else {
                print!("{}", Context::open(&cli)?.config.to_toml());
            }
            Ok(())
        }
        Command::Auth {
            command: AuthCommand::Hash,
        } => bail!("`auth hash` is not implemented yet"),
        Command::Completion { shell } => {
            clap_complete::generate(
                *shell,
                &mut Cli::command(),
                "rummarium",
                &mut std::io::stdout(),
            );
            Ok(())
        }
    }
}

/// what library commands need: library, validated config, logging set up
struct Context {
    library: Library,
    config: Config,
}

impl Context {
    // open library from start dir
    fn open(cli: &Cli) -> anyhow::Result<Self> {
        let library = Library::discover(&cli.start_dir())?;
        let config = Config::load(&library.config_path())?;
        logging::init(cli.verbosity.filter(), &config.log.level)?;
        tracing::debug!(root = %library.root().display(), "library opened");
        Ok(Self { library, config })
    }

    // resolve scopes to root-relative paths, rejects paths outside the library
    fn resolve_scopes(&self, args: &ScopeArgs) -> anyhow::Result<Vec<PathBuf>> {
        let scopes = args
            .paths
            .iter()
            .map(|path| self.library.resolve(path))
            .collect::<Result<Vec<_>, _>>()?;
        tracing::debug!(?scopes, "scopes resolved");
        Ok(scopes)
    }
}

// make start dir a library, report outcome
fn init(cli: &Cli) -> anyhow::Result<()> {
    let dir = cli.start_dir();
    match Library::init(&dir)? {
        InitOutcome::Created => println!("Created library in {}", dir.display()),
        InitOutcome::ConfigRestored => {
            println!("Library existed without config; wrote the example config")
        }
    }
    Ok(())
}
