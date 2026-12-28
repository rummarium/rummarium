//! Library discovery, `init` and path confinement.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::TestLibrary;
use rummarium::config;
use rummarium::library::{InitOutcome, Library, LibraryError, PathError};

// resolve `path` with library root as start dir
fn resolve(lib: &TestLibrary, path: impl AsRef<Path>) -> Result<PathBuf, PathError> {
    Library::discover(lib.root())
        .unwrap()
        .resolve(path.as_ref())
}

#[test]
fn discovers_root_from_subdir() {
    let lib = TestLibrary::new().dir("Videos/Old");
    let library = Library::discover(&lib.path("Videos/Old")).unwrap();
    assert_eq!(library.root(), lib.root().canonicalize().unwrap());
}

#[test]
fn nearest_library_wins() {
    let lib = TestLibrary::new().dir("inner/.rummarium");
    let library = Library::discover(&lib.path("inner")).unwrap();
    assert_eq!(library.root(), lib.path("inner").canonicalize().unwrap());
}

#[test]
fn no_data_dir_is_not_a_library() {
    let lib = TestLibrary::bare().dir("Videos");
    assert!(matches!(
        Library::discover(&lib.path("Videos")),
        Err(LibraryError::NotALibrary { .. })
    ));
}

#[test]
fn data_dir_file_is_not_a_marker() {
    let lib = TestLibrary::bare().file(".rummarium");
    assert!(matches!(
        Library::discover(lib.root()),
        Err(LibraryError::NotALibrary { .. })
    ));
}

#[test]
fn symlinked_root_is_canonicalized() {
    let lib = TestLibrary::new().file("a.mp4");
    let holder = tempfile::tempdir().unwrap();
    let alias = holder.path().join("alias");
    std::os::unix::fs::symlink(lib.root(), &alias).unwrap();
    let library = Library::discover(&alias).unwrap();
    assert_eq!(
        library.resolve(&alias.join("a.mp4")).unwrap(),
        Path::new("a.mp4")
    );
}

#[test]
fn init_creates_data_dir_and_example_config() {
    let lib = TestLibrary::bare();
    assert_eq!(Library::init(lib.root()).unwrap(), InitOutcome::Created);
    let written = fs::read_to_string(lib.path(".rummarium/config.toml")).unwrap();
    assert_eq!(written, config::EXAMPLE);
    assert!(Library::discover(lib.root()).is_ok());
    let ignore = fs::read_to_string(lib.path(".rummarium/ignore")).unwrap();
    assert!(ignore.lines().all(|l| l.is_empty() || l.starts_with('#')));
}

#[test]
fn init_refuses_existing_library_and_keeps_config() {
    let lib = TestLibrary::new().file_with(".rummarium/config.toml", "# mine");
    assert!(matches!(
        Library::init(lib.root()),
        Err(LibraryError::AlreadyLibrary { .. })
    ));
    let kept = fs::read_to_string(lib.path(".rummarium/config.toml")).unwrap();
    assert_eq!(kept, "# mine");
}

#[test]
fn init_restores_missing_config() {
    let lib = TestLibrary::new();
    assert_eq!(
        Library::init(lib.root()).unwrap(),
        InitOutcome::ConfigRestored
    );
    assert!(lib.path(".rummarium/config.toml").is_file());
}

#[test]
fn init_keeps_existing_ignore_file() {
    let lib = TestLibrary::new().file_with(".rummarium/ignore", "*.part");
    Library::init(lib.root()).unwrap();
    let kept = fs::read_to_string(lib.path(".rummarium/ignore")).unwrap();
    assert_eq!(kept, "*.part");
}

#[test]
fn init_refuses_inside_library() {
    let lib = TestLibrary::new().dir("Videos");
    assert!(matches!(
        Library::init(&lib.path("Videos")),
        Err(LibraryError::InsideLibrary { .. })
    ));
    assert!(!lib.path("Videos/.rummarium").exists());
}

#[test]
fn root_resolves_to_empty_path() {
    let lib = TestLibrary::new();
    assert_eq!(resolve(&lib, ".").unwrap(), PathBuf::new());
}

#[test]
fn relative_and_absolute_paths_inside_root() {
    let lib = TestLibrary::new().file("Videos/a.mp4");
    assert_eq!(resolve(&lib, "Videos").unwrap(), Path::new("Videos"));
    assert_eq!(
        resolve(&lib, lib.path("Videos/a.mp4")).unwrap(),
        Path::new("Videos/a.mp4")
    );
}

#[test]
fn relative_paths_use_start_dir() {
    let lib = TestLibrary::new().file("Videos/a.mp4").dir("Comics");
    let library = Library::discover(&lib.path("Videos")).unwrap();
    assert_eq!(
        library.resolve(Path::new(".")).unwrap(),
        Path::new("Videos")
    );
    assert_eq!(
        library.resolve(Path::new("a.mp4")).unwrap(),
        Path::new("Videos/a.mp4")
    );
    assert_eq!(
        library.resolve(Path::new("../Comics")).unwrap(),
        Path::new("Comics")
    );
}

#[test]
fn dotdot_staying_inside_is_normalized() {
    let lib = TestLibrary::new().dir("a").dir("b");
    assert_eq!(resolve(&lib, "a/../b").unwrap(), Path::new("b"));
}

#[test]
fn dotdot_leaving_root_is_rejected() {
    let lib = TestLibrary::new();
    assert!(matches!(
        resolve(&lib, ".."),
        Err(PathError::OutsideRoot { .. })
    ));
}

#[test]
fn absolute_path_outside_root_is_rejected() {
    let lib = TestLibrary::new();
    let outside = tempfile::tempdir().unwrap();
    assert!(matches!(
        resolve(&lib, outside.path()),
        Err(PathError::OutsideRoot { .. })
    ));
}

#[test]
fn missing_path_is_inaccessible() {
    let lib = TestLibrary::new();
    assert!(matches!(
        resolve(&lib, "nope"),
        Err(PathError::Inaccessible { .. })
    ));
}

#[test]
fn data_dir_and_contents_are_rejected() {
    let lib = TestLibrary::new().file(".rummarium/config.toml");
    for path in [".rummarium", ".rummarium/config.toml"] {
        assert!(
            matches!(resolve(&lib, path), Err(PathError::InsideDataDir { .. })),
            "{path}"
        );
    }
}

#[test]
fn similar_named_dir_is_not_data_dir() {
    let lib = TestLibrary::new().dir(".rummarium-old");
    assert_eq!(
        resolve(&lib, ".rummarium-old").unwrap(),
        Path::new(".rummarium-old")
    );
}

#[test]
fn symlink_inside_root_is_followed() {
    let lib = TestLibrary::new()
        .file("real/a.mp4")
        .symlink("link", "real");
    assert_eq!(resolve(&lib, "link").unwrap(), Path::new("real"));
    assert_eq!(
        resolve(&lib, "link/a.mp4").unwrap(),
        Path::new("real/a.mp4")
    );
}

#[test]
fn symlink_leaving_root_is_rejected() {
    let outside = tempfile::tempdir().unwrap();
    let lib = TestLibrary::new()
        .symlink("abs", outside.path())
        .symlink("rel", "..");
    for path in ["abs", "rel"] {
        assert!(
            matches!(resolve(&lib, path), Err(PathError::OutsideRoot { .. })),
            "{path}"
        );
    }
}

#[test]
fn symlink_into_data_dir_is_rejected() {
    let lib = TestLibrary::new()
        .dir(".rummarium/cache")
        .symlink("sneaky", ".rummarium/cache");
    assert!(matches!(
        resolve(&lib, "sneaky"),
        Err(PathError::InsideDataDir { .. })
    ));
}

#[test]
fn relative_to_start_dir() {
    let lib = TestLibrary::new().dir("Videos/Trip").dir("Comics");
    let library = Library::discover(&lib.path("Videos")).unwrap();
    let shown = |p: &str| library.relative_to_start(Path::new(p));
    assert_eq!(shown("Videos"), Path::new(""));
    assert_eq!(shown("Videos/Trip"), Path::new("Trip"));
    assert_eq!(shown("Comics"), Path::new("../Comics"));
    assert_eq!(shown(""), Path::new(".."));
}
