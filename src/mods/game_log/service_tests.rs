use crate::core::test_support::write_file;
use crate::mods::game_log::service::{detect_new_run, is_poll_due};
use crate::mods::game_log::state::GameLogStateProps;
use std::fs;

#[test]
fn is_poll_due_until_the_first_check() {
    let mut state = GameLogStateProps::default();
    assert!(is_poll_due(&state));
    let dir = tempfile::tempdir().unwrap();
    detect_new_run(&mut state, &dir.path().join("LogOutput.log"));
    assert!(!is_poll_due(&state));
}

#[test]
fn the_first_observation_is_never_a_new_run() {
    let dir = tempfile::tempdir().unwrap();
    let log = write_file(dir.path(), "LogOutput.log", b"old run");
    let mut state = GameLogStateProps::default();
    assert!(!detect_new_run(&mut state, &log));
}

#[test]
fn a_created_log_is_a_new_run() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("LogOutput.log");
    let mut state = GameLogStateProps::default();
    assert!(!detect_new_run(&mut state, &log));
    write_file(dir.path(), "LogOutput.log", b"started");
    assert!(detect_new_run(&mut state, &log));
}

#[test]
fn a_truncated_log_is_a_new_run_and_growth_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let log = write_file(dir.path(), "LogOutput.log", b"old run");
    let mut state = GameLogStateProps::default();
    detect_new_run(&mut state, &log);
    fs::write(&log, b"old run, more lines").unwrap();
    assert!(!detect_new_run(&mut state, &log));
    fs::write(&log, b"new").unwrap();
    assert!(detect_new_run(&mut state, &log));
}

#[test]
fn switching_logs_is_not_a_new_run() {
    let dir = tempfile::tempdir().unwrap();
    let first = write_file(dir.path(), "first.log", b"long first log");
    let second = write_file(dir.path(), "second.log", b"short");
    let mut state = GameLogStateProps::default();
    detect_new_run(&mut state, &first);
    assert!(!detect_new_run(&mut state, &second));
    assert_eq!(state.watched.as_deref(), Some(second.as_path()));
}

#[test]
fn a_deleted_log_is_not_a_new_run() {
    let dir = tempfile::tempdir().unwrap();
    let log = write_file(dir.path(), "LogOutput.log", b"run");
    let mut state = GameLogStateProps::default();
    detect_new_run(&mut state, &log);
    fs::remove_file(&log).unwrap();
    assert!(!detect_new_run(&mut state, &log));
    assert_eq!(state.last_length, None);
}
