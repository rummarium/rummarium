//! End-to-end checks of the built binary.

mod common;

use std::path::Path;
use std::process::{Command, Output};

use common::TestLibrary;
use rummarium::config;

// run binary with `args` in `cwd`
fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rummarium"))
        .args(args)
        .current_dir(cwd)
        .env_remove("RUST_LOG")
        .output()
        .unwrap()
}

// stdout as text
fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

// stderr as text
fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

// assert failure with `needle` in stderr
fn assert_fails_with(output: &Output, needle: &str) {
    assert!(!output.status.success());
    assert!(stderr(output).contains(needle), "{}", stderr(output));
}

#[test]
fn completion_works_outside_library() {
    let output = run(TestLibrary::bare().root(), &["completion", "bash"]);
    assert!(output.status.success());
    assert!(stdout(&output).contains("rummarium"));
}

#[test]
fn library_command_outside_library_fails() {
    let output = run(TestLibrary::bare().root(), &["catalog", "index"]);
    assert_fails_with(&output, "not inside a library");
}

#[test]
fn init_then_config_show() {
    let lib = TestLibrary::bare();
    assert!(run(lib.root(), &["init"]).status.success());
    let output = run(lib.root(), &["config", "show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("level = \"info\""));
}

#[test]
fn config_show_example_needs_no_library() {
    let output = run(TestLibrary::bare().root(), &["config", "show", "--example"]);
    assert!(output.status.success());
    assert_eq!(stdout(&output), config::EXAMPLE);
}

#[test]
fn default_scope_is_current_dir() {
    let lib = TestLibrary::new().dir("Videos");
    let output = run(&lib.path("Videos"), &["-v", "catalog", "index"]);
    assert_fails_with(&output, "not implemented");
    assert!(
        stderr(&output).contains(r#"scopes=["Videos"]"#),
        "{}",
        stderr(&output)
    );
}

#[test]
fn directory_flag_sets_start_dir() {
    let lib = TestLibrary::new().dir("Videos");
    let outside = TestLibrary::bare();
    let videos = lib.path("Videos");
    let output = run(
        outside.root(),
        &["-C", videos.to_str().unwrap(), "-v", "catalog", "index"],
    );
    assert!(
        stderr(&output).contains(r#"scopes=["Videos"]"#),
        "{}",
        stderr(&output)
    );
}

#[test]
fn scope_outside_root_is_rejected() {
    let lib = TestLibrary::new();
    assert_fails_with(
        &run(lib.root(), &["catalog", "index", ".."]),
        "outside the library root",
    );
}

#[test]
fn invalid_config_is_reported() {
    let lib = TestLibrary::new().file_with(".rummarium/config.toml", "typo = 1");
    assert_fails_with(&run(lib.root(), &["config", "show"]), "invalid config file");
}

#[test]
fn invalid_log_level_is_reported() {
    let lib = TestLibrary::new().file_with(".rummarium/config.toml", "[log]\nlevel = \"=,=\"");
    assert_fails_with(&run(lib.root(), &["run"]), "log.level");
}

#[test]
fn catalog_list_smoke() {
    let lib = TestLibrary::new()
        .file("Videos/Trip.mkv")
        .file("Comics/vol1.cbz")
        .file("Photos/a.jpg");
    let output = run(lib.root(), &["catalog", "list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        ["Trip", "vol1.cbz", "Photos/"]
            .iter()
            .all(|s| out.contains(s)),
        "{out}"
    );
}
