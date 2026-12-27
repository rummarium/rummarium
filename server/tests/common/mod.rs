//! Shared integration test helpers. Fixtures are generated at test time, never committed.

// each test file compiles this module separately and uses only part of it
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

/// Temporary library root, deleted on drop. Builders create entries relative to it.
pub struct TestLibrary {
    dir: TempDir,
}

impl TestLibrary {
    /// Library with empty data dir, no config.
    pub fn new() -> Self {
        Self::bare().dir(".rummarium")
    }

    /// Plain temp dir, not a library.
    pub fn bare() -> Self {
        Self {
            dir: tempfile::tempdir().expect("create temp dir"),
        }
    }

    /// Root path.
    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    /// Absolute path of `rel` inside the root.
    pub fn path(&self, rel: &str) -> PathBuf {
        self.root().join(rel)
    }

    /// Create empty file, incl. parent dirs.
    pub fn file(self, rel: &str) -> Self {
        self.file_with(rel, "")
    }

    /// Create file with `content`, incl. parent dirs.
    pub fn file_with(self, rel: &str, content: &str) -> Self {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        self
    }

    /// Create directory, incl. parents.
    pub fn dir(self, rel: &str) -> Self {
        fs::create_dir_all(self.path(rel)).unwrap();
        self
    }

    /// Create symlink `rel` to `target`; target stored as given, may be relative.
    pub fn symlink(self, rel: &str, target: impl AsRef<Path>) -> Self {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(target, &path).unwrap();
        self
    }
}
