//! Real process + file integration tests. No external test crates needed.
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        loop {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("unit3_practice_test_{}_{}", std::process::id(), id));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("Could not create test directory: {error}"),
            }
        }
    }

    fn file(&self, text: &str) -> PathBuf {
        let path = self.0.join("scores.txt");
        fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_unit3_practice"))
}

#[test]
fn reads_file_filters_scores_and_prints_the_result() {
    let dir = TestDir::new();
    let path = dir.file("80 40 50 60 80\n");
    let output = command().arg("50").arg(path).output().unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "80 50 60 80\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn empty_input_produces_an_empty_output_line() {
    let dir = TestDir::new();
    let output = command().arg("50").arg(dir.file("")).output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"\n");
}

#[test]
fn invalid_score_has_error_output_and_failure_status() {
    let dir = TestDir::new();
    let output = command().arg("50").arg(dir.file("80 bad 60")).output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "Invalid score: bad\n");
}

#[test]
fn missing_arguments_show_usage() {
    let output = command().output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains("Usage:"));
}

#[test]
fn invalid_pass_mark_is_reported() {
    let dir = TestDir::new();
    let output = command().arg("fifty").arg(dir.file("80")).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr).unwrap().contains("Pass mark must be an integer"));
}

#[test]
fn missing_file_is_reported() {
    let dir = TestDir::new();
    let output = command().arg("50").arg(dir.0.join("missing.txt")).output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains("Could not read"));
}
