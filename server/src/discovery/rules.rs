//! Ignore rules: a chain of gitignore matchers, deepest directory first.
//!
//! Precedence, highest first: `.mediaignore` of deeper dirs, `.mediaignore` of
//! shallower dirs, `<data dir>/ignore`, built-in rules. The first matcher with an
//! opinion (ignore, or re-include via `!`) decides.

use std::path::Path;
use std::sync::Arc;

use ignore::Match;
use ignore::gitignore::{Gitignore, GitignoreBuilder};

/// Per-directory ignore file name, gitignore syntax, relative to its directory.
pub const MEDIAIGNORE: &str = ".mediaignore";

/// Lowest precedence; a `!pattern` in any ignore file re-includes.
const BUILT_IN: &[&str] = &[
    // hidden entries
    ".*",
    // NAS and OS system folders (`#` must be escaped, it starts a comment)
    "@eaDir",
    r"\#recycle",
    r"\#snapshot",
    "$RECYCLE.BIN",
    "System Volume Information",
    "lost+found",
];

/// One link of the chain: a matcher and the rules of the parent directories.
pub struct IgnoreRules {
    matcher: Gitignore,
    parent: Option<Arc<IgnoreRules>>,
}

impl IgnoreRules {
    /// Built-in rules plus the library-wide `ignore_file` (if present), both relative to `root`.
    pub fn base(root: &Path, ignore_file: &Path) -> Arc<Self> {
        let mut builder = GitignoreBuilder::new(root);
        for line in BUILT_IN {
            builder
                .add_line(None, line)
                .expect("built-in ignore rules are valid");
        }
        let built_in = Arc::new(Self {
            matcher: builder.build().expect("built-in ignore rules are valid"),
            parent: None,
        });
        // never follow a symlinked ignore file, it may point outside the root
        match ignore_file.symlink_metadata() {
            Ok(meta) if meta.is_file() => built_in.child(root, ignore_file),
            _ => built_in,
        }
    }

    /// Rules for `dir` with its ignore `file` added on top.
    pub fn child(self: &Arc<Self>, dir: &Path, file: &Path) -> Arc<Self> {
        let mut builder = GitignoreBuilder::new(dir);
        if let Some(err) = builder.add(file) {
            // partial errors (e.g. one bad glob) keep the valid lines
            tracing::warn!(file = %file.display(), "ignore file: {err}");
        }
        let matcher = builder.build().unwrap_or_else(|err| {
            tracing::warn!(file = %file.display(), "ignore file skipped: {err}");
            Gitignore::empty()
        });
        Arc::new(Self {
            matcher,
            parent: Some(Arc::clone(self)),
        })
    }

    /// Whether the entry at absolute `path` is excluded.
    pub fn is_ignored(&self, path: &Path, is_dir: bool) -> bool {
        let mut rules = Some(self);
        while let Some(current) = rules {
            match current.matcher.matched(path, is_dir) {
                Match::Ignore(_) => return true,
                Match::Whitelist(_) => return false,
                Match::None => rules = current.parent.as_deref(),
            }
        }
        false
    }
}
