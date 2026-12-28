//! Discovery: walk the library in parallel and deliver one [`DirectorySnapshot`] per directory.
//!
//! - Ignore rules: built-in, `<data dir>/ignore`, `.mediaignore` (see `rules`).
//!   No ignore file outside the root is ever read, also when walking a scope.
//! - Every `.rummarium/` dir is skipped, at any depth, regardless of rules.
//! - Symlinks resolving inside the root are followed and listed under the link's
//!   path (duplicates are fine); ones resolving outside are skipped with a warning,
//!   as are links back into their own ancestors (loops).

mod rules;
mod walker;

use std::path::PathBuf;

use crate::library::Library;

/// The media-relevant files of one directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorySnapshot {
    /// Root-relative path as walked (through symlinks, not resolved); root = "".
    pub dir: PathBuf,
    /// File names, sorted bytewise. Ignored, hidden and non-UTF-8 names excluded.
    pub files: Vec<String>,
}

/// Walk `scopes` (root-relative dirs from [`Library::resolve`]) and call `on_dir`
/// for every directory reached, from many threads, in no particular order.
pub fn walk<F>(library: &Library, scopes: &[PathBuf], on_dir: F)
where
    F: Fn(DirectorySnapshot) + Sync,
{
    walker::walk(library, scopes, on_dir);
}
