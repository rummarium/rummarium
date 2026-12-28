//! Directory walking: ignore rules, hidden entries, data dirs, scopes, symlinks.

mod common;

use std::path::PathBuf;
use std::sync::Mutex;

use common::TestLibrary;
use rummarium::discovery;
use rummarium::library::Library;

/// Walk `scopes` (relative to the root) and return `dir/file` paths, sorted.
fn walk(lib: &TestLibrary, scopes: &[&str]) -> Vec<String> {
    let library = Library::discover(lib.root()).unwrap();
    let scopes: Vec<PathBuf> = scopes
        .iter()
        .map(|s| library.resolve(&lib.path(s)).unwrap())
        .collect();
    let found = Mutex::new(Vec::new());
    discovery::walk(&library, &scopes, |snapshot| {
        let mut found = found.lock().unwrap();
        for file in snapshot.files {
            found.push(snapshot.dir.join(file).display().to_string());
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort();
    found
}

/// Walk the whole library.
fn walk_all(lib: &TestLibrary) -> Vec<String> {
    walk(lib, &[""])
}

#[test]
fn reports_every_directory_with_sorted_files() {
    let lib = TestLibrary::new()
        .file("b.mp4")
        .file("a/c.jpg")
        .file("a/b.jpg")
        .dir("empty");
    let library = Library::discover(lib.root()).unwrap();
    let snapshots = Mutex::new(Vec::new());
    discovery::walk(&library, &[PathBuf::new()], |s| {
        snapshots.lock().unwrap().push(s)
    });
    let mut snapshots = snapshots.into_inner().unwrap();
    snapshots.sort_by(|a, b| a.dir.cmp(&b.dir));
    let summary: Vec<_> = snapshots
        .iter()
        .map(|s| (s.dir.display().to_string(), s.files.clone()))
        .collect();
    assert_eq!(
        summary,
        [
            ("".into(), vec!["b.mp4".to_string()]),
            ("a".into(), vec!["b.jpg".into(), "c.jpg".into()]),
            ("empty".into(), vec![]),
        ]
    );
}

#[test]
fn hidden_entries_and_system_folders_are_skipped() {
    let lib = TestLibrary::new()
        .file("keep.mp4")
        .file(".hidden.mp4")
        .file(".hiddendir/a.mp4")
        .file("@eaDir/thumb.jpg")
        .file("#recycle/old.mp4")
        .file("$RECYCLE.BIN/old.mp4")
        .file("lost+found/x.mp4");
    assert_eq!(walk_all(&lib), ["keep.mp4"]);
}

#[test]
fn library_ignore_file_can_reinclude_built_in() {
    let lib = TestLibrary::new()
        .file_with(".rummarium/ignore", "!.special\n*.part\n")
        .file(".special/a.mp4")
        .file("b.mp4.part")
        .file("b.mp4");
    assert_eq!(walk_all(&lib), [".special/a.mp4", "b.mp4"]);
}

#[test]
fn data_dirs_are_skipped_at_any_depth_even_if_reincluded() {
    let lib = TestLibrary::new()
        .file_with(".rummarium/ignore", "!.rummarium\n!.rummarium/**\n")
        .file(".rummarium/cache/x.jpg")
        .file("nested/.rummarium/y.jpg")
        .file("nested/z.jpg");
    assert_eq!(walk_all(&lib), ["nested/z.jpg"]);
}

#[test]
fn mediaignore_is_relative_to_its_dir() {
    let lib = TestLibrary::new()
        .file_with("a/.mediaignore", "/skip/\nextra.mp4\n")
        .file("a/skip/x.mp4")
        .file("a/b/skip/y.mp4")
        .file("a/b/extra.mp4")
        .file("skip/z.mp4");
    assert_eq!(walk_all(&lib), ["a/b/skip/y.mp4", "skip/z.mp4"]);
}

#[test]
fn deeper_mediaignore_wins() {
    let lib = TestLibrary::new()
        .file_with(".rummarium/ignore", "*.jpg\n")
        .file_with("a/.mediaignore", "!*.jpg\n*.mp4\n")
        .file_with("a/b/.mediaignore", "!keep.mp4\n")
        .file("top.jpg")
        .file("a/x.jpg")
        .file("a/x.mp4")
        .file("a/b/keep.mp4")
        .file("a/b/drop.mp4");
    assert_eq!(walk_all(&lib), ["a/b/keep.mp4", "a/x.jpg"]);
}

#[test]
fn scope_applies_rules_of_parent_dirs() {
    let lib = TestLibrary::new()
        .file_with(".mediaignore", "*.jpg\n")
        .file("a/b/x.jpg")
        .file("a/b/y.mp4")
        .file("a/other.mp4")
        .file("c/z.mp4");
    assert_eq!(walk(&lib, &["a/b"]), ["a/b/y.mp4"]);
}

#[test]
fn ignored_scope_yields_nothing() {
    let lib = TestLibrary::new()
        .file_with(".mediaignore", "private/\n")
        .file("private/sub/x.mp4");
    assert!(walk(&lib, &["private/sub"]).is_empty());
}

#[test]
fn overlapping_scopes_are_walked_once() {
    let lib = TestLibrary::new()
        .file("a/x.mp4")
        .file("a/b/y.mp4")
        .file("c/z.mp4");
    assert_eq!(walk(&lib, &["a/b", "a", "a/b"]), ["a/b/y.mp4", "a/x.mp4"]);
}

#[test]
fn in_root_symlinks_are_listed_under_the_link() {
    let lib = TestLibrary::new()
        .file("real/x.mp4")
        .symlink("link", "real")
        .symlink("file.mp4", "real/x.mp4");
    assert_eq!(walk_all(&lib), ["file.mp4", "link/x.mp4", "real/x.mp4"]);
}

#[test]
fn symlinks_outside_root_and_broken_ones_are_skipped() {
    let outside = TestLibrary::bare().file("secret.mp4");
    let lib = TestLibrary::new()
        .file("keep.mp4")
        .symlink("out", outside.root())
        .symlink("out.mp4", outside.path("secret.mp4"))
        .symlink("broken.mp4", "missing.mp4");
    assert_eq!(walk_all(&lib), ["keep.mp4"]);
}

#[test]
fn symlink_into_data_dir_is_skipped() {
    let lib = TestLibrary::new()
        .file(".rummarium/cache/x.jpg")
        .symlink("cache", ".rummarium/cache");
    assert!(walk_all(&lib).is_empty());
}

#[test]
fn symlink_loops_are_skipped() {
    let lib = TestLibrary::new()
        .file("a/x.mp4")
        .symlink("a/up", "..")
        .symlink("a/self", ".")
        .file("b/y.mp4")
        .symlink("a/to_b", "../b")
        .symlink("b/to_a", "../a");
    // a/to_b → b is fine once; from there b/to_a would re-enter a
    assert_eq!(
        walk_all(&lib),
        ["a/to_b/y.mp4", "a/x.mp4", "b/to_a/x.mp4", "b/y.mp4"]
    );
}

#[test]
fn symlinked_mediaignore_is_not_read() {
    let outside = TestLibrary::bare().file_with("rules", "*.mp4\n");
    let lib = TestLibrary::new()
        .symlink(".mediaignore", outside.path("rules"))
        .file("x.mp4");
    assert_eq!(walk_all(&lib), ["x.mp4"]);
}

#[test]
fn unicode_names_are_kept_invalid_utf8_skipped() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let lib = TestLibrary::new().file("旅行 2019.mp4").file("Café.jpg");
    // `Café` encoded as Latin-1, as old tools or mis-mounted shares produce
    std::fs::File::create(lib.root().join(OsStr::from_bytes(b"Caf\xe9.jpg"))).unwrap();
    assert_eq!(walk_all(&lib), ["Café.jpg", "旅行 2019.mp4"]);
}
