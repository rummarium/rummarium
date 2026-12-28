//! The parallel walker: one rayon task per directory.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use super::DirectorySnapshot;
use super::rules::{IgnoreRules, MEDIAIGNORE};
use crate::library::{DATA_DIR_NAME, Library};

/// See [`super::walk`].
pub fn walk<F>(library: &Library, scopes: &[PathBuf], on_dir: F)
where
    F: Fn(DirectorySnapshot) + Sync,
{
    let walker = Walker {
        root: library.root(),
        on_dir,
    };
    let base = IgnoreRules::base(library.root(), &library.ignore_path());
    let starts: Vec<Dir> = outermost(scopes)
        .into_iter()
        .filter_map(|scope| walker.scope_start(&base, scope))
        .collect();
    rayon::scope(|s| {
        for start in starts {
            s.spawn(|s| walker.walk_dir(s, start));
        }
    });
}

/// Scopes without those inside another scope, so nothing is walked twice.
fn outermost(scopes: &[PathBuf]) -> Vec<&Path> {
    let mut sorted: Vec<&Path> = scopes.iter().map(PathBuf::as_path).collect();
    sorted.sort();
    sorted.dedup();
    let mut kept: Vec<&Path> = Vec::new();
    for scope in sorted {
        // sorted, so an enclosing scope comes before its subpaths
        if !kept.iter().any(|outer| scope.starts_with(outer)) {
            kept.push(scope);
        }
    }
    kept
}

struct Walker<'a, F> {
    root: &'a Path,
    on_dir: F,
}

/// A directory waiting to be read.
struct Dir {
    /// root-relative, as walked
    rel: PathBuf,
    /// canonical location, for loop detection
    real: PathBuf,
    /// rules of the parent dirs (this dir's own ignore file is added when read)
    rules: Arc<IgnoreRules>,
    /// real locations of the dirs above, as walked
    ancestors: Option<Arc<Ancestor>>,
}

struct Ancestor {
    real: PathBuf,
    parent: Option<Arc<Ancestor>>,
}

impl Ancestor {
    /// Whether descending into `target` would revisit this dir or one above it.
    fn loops_into(&self, target: &Path) -> bool {
        let mut current = Some(self);
        while let Some(ancestor) = current {
            if ancestor.real.starts_with(target) {
                return true;
            }
            current = ancestor.parent.as_deref();
        }
        false
    }
}

impl<F> Walker<'_, F>
where
    F: Fn(DirectorySnapshot) + Sync,
{
    /// Start of a scope with the rules of all dirs above it; `None` if excluded or not a dir.
    fn scope_start(&self, base: &Arc<IgnoreRules>, scope: &Path) -> Option<Dir> {
        if scope.components().any(|c| c.as_os_str() == DATA_DIR_NAME) {
            tracing::warn!(scope = %scope.display(), "scope is inside a data dir, skipped");
            return None;
        }
        if !self.root.join(scope).is_dir() {
            tracing::warn!(scope = %scope.display(), "scope is not a directory, skipped");
            return None;
        }
        // scopes are canonical (resolved), so walked path = real path
        let mut rules = Arc::clone(base);
        let mut ancestors = None;
        let mut dir = self.root.to_path_buf();
        for component in scope.components() {
            let Component::Normal(name) = component else {
                continue;
            };
            rules = with_ignore_file(&rules, &dir);
            ancestors = Some(Arc::new(Ancestor {
                real: dir.clone(),
                parent: ancestors,
            }));
            dir.push(name);
            if rules.is_ignored(&dir, true) {
                tracing::warn!(scope = %scope.display(), "scope is excluded by ignore rules, skipped");
                return None;
            }
        }
        Some(Dir {
            rel: scope.to_path_buf(),
            real: dir,
            rules,
            ancestors,
        })
    }

    /// Read one dir, report its snapshot, queue its subdirs.
    fn walk_dir<'s>(&'s self, s: &rayon::Scope<'s>, dir: Dir) {
        let path = self.root.join(&dir.rel);
        let rules = with_ignore_file(&dir.rules, &path);
        let here = Arc::new(Ancestor {
            real: dir.real.clone(),
            parent: dir.ancestors,
        });
        let mut files = Vec::new();
        for (name, kind) in read_entries(&path) {
            if name == DATA_DIR_NAME {
                continue;
            }
            let entry = path.join(&name);
            let (is_dir, real) = match kind {
                EntryKind::Dir => (true, dir.real.join(&name)),
                EntryKind::File => (false, PathBuf::new()),
                EntryKind::Symlink => match self.follow(&entry) {
                    Some(target) => target,
                    None => continue,
                },
            };
            if rules.is_ignored(&entry, is_dir) {
                tracing::trace!(path = %entry.display(), "ignored");
                continue;
            }
            if !is_dir {
                files.push(name);
            } else if here.loops_into(&real) {
                tracing::warn!(path = %entry.display(), "symlink loop, skipped");
            } else {
                let child = Dir {
                    rel: dir.rel.join(&name),
                    real,
                    rules: Arc::clone(&rules),
                    ancestors: Some(Arc::clone(&here)),
                };
                s.spawn(move |s| self.walk_dir(s, child));
            }
        }
        files.sort();
        (self.on_dir)(DirectorySnapshot {
            dir: dir.rel,
            files,
        });
    }

    /// Resolve a symlink: `(is_dir, canonical target)` if it stays inside the root.
    fn follow(&self, link: &Path) -> Option<(bool, PathBuf)> {
        let target = match link.canonicalize() {
            Ok(target) => target,
            Err(err) => {
                tracing::warn!(path = %link.display(), "broken symlink, skipped: {err}");
                return None;
            }
        };
        let Ok(rel) = target.strip_prefix(self.root) else {
            tracing::warn!(path = %link.display(), "symlink points outside the library, skipped");
            return None;
        };
        if rel.components().any(|c| c.as_os_str() == DATA_DIR_NAME) {
            tracing::debug!(path = %link.display(), "symlink into a data dir, skipped");
            return None;
        }
        let meta = fs::metadata(&target).ok()?;
        if meta.is_dir() {
            Some((true, target))
        } else if meta.is_file() {
            Some((false, target))
        } else {
            None
        }
    }
}

/// `rules` plus `dir`'s `.mediaignore`, if it is a regular file (never a symlink).
fn with_ignore_file(rules: &Arc<IgnoreRules>, dir: &Path) -> Arc<IgnoreRules> {
    let file = dir.join(MEDIAIGNORE);
    match file.symlink_metadata() {
        Ok(meta) if meta.is_file() => rules.child(dir, &file),
        _ => Arc::clone(rules),
    }
}

enum EntryKind {
    Dir,
    File,
    Symlink,
}

/// Entries of `dir` with UTF-8 names; other names, special files and errors are logged and skipped.
fn read_entries(dir: &Path) -> Vec<(String, EntryKind)> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) => {
            tracing::warn!(dir = %dir.display(), "cannot read directory: {err}");
            return Vec::new();
        }
    };
    let mut result = Vec::new();
    for entry in entries {
        let entry = match entry.and_then(|e| e.file_type().map(|t| (e, t))) {
            Ok(entry) => entry,
            Err(err) => {
                tracing::warn!(dir = %dir.display(), "cannot read entry: {err}");
                continue;
            }
        };
        let (entry, file_type) = entry;
        let Ok(name) = entry.file_name().into_string() else {
            tracing::warn!(path = %entry.path().display(), "name is not valid UTF-8, skipped");
            continue;
        };
        let kind = if file_type.is_dir() {
            EntryKind::Dir
        } else if file_type.is_file() {
            EntryKind::File
        } else if file_type.is_symlink() {
            EntryKind::Symlink
        } else {
            continue; // sockets, fifos, devices
        };
        result.push((name, kind));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::outermost;
    use std::path::PathBuf;

    #[test]
    fn nested_scopes_collapse() {
        let scopes: Vec<PathBuf> = ["a/b", "a", "c", "a/b/c", "ab", "c"]
            .iter()
            .map(PathBuf::from)
            .collect();
        let kept: Vec<_> = outermost(&scopes)
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        assert_eq!(kept, ["a", "ab", "c"]);
    }

    #[test]
    fn root_scope_covers_everything() {
        let scopes = vec![PathBuf::from("a"), PathBuf::new()];
        assert_eq!(outermost(&scopes), [PathBuf::new()]);
    }
}
