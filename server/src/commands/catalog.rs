//! `catalog …`: index, watch and list.

use std::io::{self, Write};
use std::sync::Mutex;

use anyhow::{Context as _, bail};

use super::Context;
use crate::cli::{CatalogCommand, Cli, ScopeArgs};
use crate::discovery;
use crate::grouping::{self, AssetRole, MediaItemDraft};
use crate::library::display_relative;
use crate::media::MediaKind;

pub fn execute(cli: &Cli, command: &CatalogCommand) -> anyhow::Result<()> {
    let ctx = Context::open(cli)?;
    match command {
        CatalogCommand::Index(args) => {
            ctx.resolve_scopes(args)?;
            bail!("`catalog index` is not implemented yet")
        }
        CatalogCommand::Watch(args) => {
            ctx.resolve_scopes(args)?;
            bail!("`catalog watch` is not implemented yet")
        }
        CatalogCommand::List(args) => list(&ctx, args),
    }
}

// walk and group the scopes, print items per directory
fn list(ctx: &Context, args: &ScopeArgs) -> anyhow::Result<()> {
    let scopes = ctx.resolve_scopes(args)?;
    let found = Mutex::new(Vec::new());
    discovery::walk(&ctx.library, &scopes, |snapshot| {
        let items = grouping::group_directory(&snapshot);
        if !items.is_empty() {
            found.lock().unwrap().push((snapshot.dir, items));
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let item_count: usize = found.iter().map(|(_, items)| items.len()).sum();
    tracing::info!(items = item_count, dirs = found.len(), "listed");

    let mut out = io::BufWriter::new(io::stdout().lock());
    let result = found.iter().try_for_each(|(dir, items)| {
        let shown = ctx.library.relative_to_start(dir);
        writeln!(out, "{}/", display_relative(&shown))?;
        items
            .iter()
            .try_for_each(|item| writeln!(out, "  {}", describe(item)))
    });
    match result.and_then(|()| out.flush()) {
        // reader went away (`| head`): not an error
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result.context("cannot write output"),
    }
}

// one output line: kind, name, counts
fn describe(item: &MediaItemDraft) -> String {
    let plural = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    let main = item.count(AssetRole::Main);
    let sidecars = item.count(AssetRole::Sidecar);
    let mut counts = Vec::new();
    match item.kind {
        MediaKind::Video if main > 1 => counts.push(plural(main, "variant")),
        MediaKind::Gallery => counts.push(plural(main, "image")),
        _ => {}
    }
    if sidecars > 0 {
        counts.push(plural(sidecars, "sidecar"));
    }
    let mut line = format!("{:<8} {}", item.kind.label(), item.name);
    if !counts.is_empty() {
        if !item.name.is_empty() {
            line.push(' ');
        }
        line.push_str(&format!("({})", counts.join(", ")));
    }
    line
}
