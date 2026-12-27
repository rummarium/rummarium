//! Logging via tracing, to stderr so stdout stays clean for command output.

use std::io::IsTerminal;

use anyhow::Context;
use tracing_subscriber::EnvFilter;

/// origin of the active log filter, shown in errors
#[derive(Debug, PartialEq, Eq)]
enum Source {
    Cli,
    Env,
    Config,
}

/// Install the global logger. Precedence: -v/-q, RUST_LOG, config.
pub fn init(cli: Option<&str>, config: &str) -> anyhow::Result<()> {
    let env = std::env::var(EnvFilter::DEFAULT_ENV).ok();
    let (filter, source) = choose_filter(cli, env.as_deref(), config);
    let filter = EnvFilter::try_new(filter)
        .with_context(|| format!("invalid log level {filter:?} (from {source:?})"))?;
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        // no color codes in pipes, files or `docker logs`
        .with_ansi(std::io::stderr().is_terminal())
        .init();
    Ok(())
}

// first non-empty filter by precedence; config always has one
fn choose_filter<'a>(
    cli: Option<&'a str>,
    env: Option<&'a str>,
    config: &'a str,
) -> (&'a str, Source) {
    [(cli, Source::Cli), (env, Source::Env)]
        .into_iter()
        .find_map(|(filter, source)| filter.filter(|f| !f.trim().is_empty()).map(|f| (f, source)))
        .unwrap_or((config, Source::Config))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_wins() {
        assert_eq!(
            choose_filter(Some("warn"), Some("debug"), "trace"),
            ("warn", Source::Cli)
        );
    }

    #[test]
    fn env_beats_config() {
        assert_eq!(
            choose_filter(None, Some("debug"), "trace"),
            ("debug", Source::Env)
        );
    }

    #[test]
    fn config_is_fallback() {
        assert_eq!(
            choose_filter(None, None, "trace"),
            ("trace", Source::Config)
        );
    }

    #[test]
    fn empty_env_is_skipped() {
        assert_eq!(
            choose_filter(None, Some(" "), "info"),
            ("info", Source::Config)
        );
    }
}
