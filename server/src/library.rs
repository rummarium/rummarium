//! Library discovery, `init` and path confinement.
//!
//! Library = directory containing a `.rummarium/` data dir,
//! found by walking up from the start dir like git.
//! Nothing outside the root is read or written; the data dir is never media.
//! Symlinks pointing outside the root are rejected.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config;

/// Data dir name; its presence marks a library root.
pub const DATA_DIR_NAME: &str = ".rummarium";
const CONFIG_FILE_NAME: &str = "config.toml";

/// Errors finding or creating a library.
#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("cannot access {}", path.display())]
    Inaccessible {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(
        "not inside a library: no {DATA_DIR_NAME}/ in {} or its parents (create one with `rummarium init`)",
        start.display()
    )]
    NotALibrary { start: PathBuf },
    #[error("{} is already a library", root.display())]
    AlreadyLibrary { root: PathBuf },
    #[error("cannot create a library inside the library {}", root.display())]
    InsideLibrary { root: PathBuf },
    #[error("cannot write {}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Errors confining a path to the library.
#[derive(Debug, thiserror::Error)]
pub enum PathError {
    #[error("cannot access {}", path.display())]
    Inaccessible {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{} is outside the library root", path.display())]
    OutsideRoot { path: PathBuf },
    #[error("{} is inside the data dir ({DATA_DIR_NAME})", path.display())]
    InsideDataDir { path: PathBuf },
}

/// Result of `init`.
#[derive(Debug, PartialEq, Eq)]
pub enum InitOutcome {
    /// New data dir and example config.
    Created,
    /// Existing library had no config; example config written.
    ConfigRestored,
}

#[derive(Debug)]
pub struct Library {
    /// canonical root, absolute and symlink-free
    root: PathBuf,
    /// canonical start dir, base for relative paths
    cwd: PathBuf,
}

impl Library {
    /// Find the library containing `start`: nearest dir with a data dir, `start` included.
    pub fn discover(start: &Path) -> Result<Self, LibraryError> {
        let cwd = canonicalize(start)?;
        let root = cwd
            .ancestors()
            .find(|dir| is_library_root(dir))
            .ok_or_else(|| LibraryError::NotALibrary { start: cwd.clone() })?
            .to_path_buf();
        Ok(Self { root, cwd })
    }

    /// Make `dir` a library: create data dir and example config.
    ///
    /// Refuses inside another library. Never overwrites a config;
    /// a library without config only gets the example config.
    pub fn init(dir: &Path) -> Result<InitOutcome, LibraryError> {
        let dir = canonicalize(dir)?;
        let data_dir = dir.join(DATA_DIR_NAME);
        let outcome = if is_library_root(&dir) {
            if data_dir.join(CONFIG_FILE_NAME).exists() {
                return Err(LibraryError::AlreadyLibrary { root: dir });
            }
            InitOutcome::ConfigRestored
        } else {
            if let Some(root) = dir.ancestors().skip(1).find(|d| is_library_root(d)) {
                return Err(LibraryError::InsideLibrary {
                    root: root.to_path_buf(),
                });
            }
            fs::create_dir(&data_dir).map_err(|source| LibraryError::Write {
                path: data_dir.clone(),
                source,
            })?;
            InitOutcome::Created
        };
        let config_path = data_dir.join(CONFIG_FILE_NAME);
        // `create_new`: fail instead of overwriting a file created meanwhile
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&config_path)
            .and_then(|mut file| io::Write::write_all(&mut file, config::EXAMPLE.as_bytes()))
            .map_err(|source| LibraryError::Write {
                path: config_path,
                source,
            })?;
        Ok(outcome)
    }

    /// Canonical library root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `<root>/.rummarium`.
    pub fn data_dir(&self) -> PathBuf {
        self.root.join(DATA_DIR_NAME)
    }

    /// `<data dir>/config.toml`, may not exist.
    pub fn config_path(&self) -> PathBuf {
        self.data_dir().join(CONFIG_FILE_NAME)
    }

    /// Confine `path` to the library, return it relative to the root; root itself = "".
    ///
    /// Relative paths are based on the start dir. Path must exist;
    /// `..` and symlinks are resolved before checking.
    pub fn resolve(&self, path: &Path) -> Result<PathBuf, PathError> {
        let canonical =
            self.cwd
                .join(path)
                .canonicalize()
                .map_err(|source| PathError::Inaccessible {
                    path: path.to_path_buf(),
                    source,
                })?;
        let relative = canonical
            .strip_prefix(&self.root)
            .map_err(|_| PathError::OutsideRoot {
                path: path.to_path_buf(),
            })?;
        if relative.starts_with(DATA_DIR_NAME) {
            return Err(PathError::InsideDataDir {
                path: path.to_path_buf(),
            });
        }
        Ok(relative.to_path_buf())
    }
}

// dir contains a data dir
fn is_library_root(dir: &Path) -> bool {
    dir.join(DATA_DIR_NAME).is_dir()
}

// canonicalize, errors as `LibraryError::Inaccessible`
fn canonicalize(path: &Path) -> Result<PathBuf, LibraryError> {
    path.canonicalize()
        .map_err(|source| LibraryError::Inaccessible {
            path: path.to_path_buf(),
            source,
        })
}
