use crate::core::app_error::AppErrorEnum;
use crate::core::fs_ops::{
    entry_name, list_dir, modified_at, rename, strip_suffix_ignore_case, with_name_suffix,
    without_name_suffix, write_atomically,
};
use crate::core::test_support::{file_names, write_file};
use std::fs;
use std::path::Path;

#[test]
fn entry_name_returns_the_file_name() {
    assert_eq!(entry_name(Path::new("mods/Plugin.dll")), "Plugin.dll");
}

#[test]
fn entry_name_is_empty_without_a_file_name() {
    assert_eq!(entry_name(Path::new("..")), "");
}

#[test]
fn with_name_suffix_appends_to_the_file_name() {
    assert_eq!(
        with_name_suffix(Path::new("mods/Plugin.dll"), ".disabled"),
        Path::new("mods/Plugin.dll.disabled")
    );
}

#[test]
fn strip_suffix_ignore_case_matches_any_ascii_case() {
    assert_eq!(
        strip_suffix_ignore_case("Plugin.DLL", ".dll"),
        Some("Plugin")
    );
}

#[test]
fn strip_suffix_ignore_case_rejects_missing_or_longer_suffixes() {
    assert_eq!(strip_suffix_ignore_case("Plugin.cfg", ".dll"), None);
    assert_eq!(strip_suffix_ignore_case("dll", ".dll"), None);
}

#[test]
fn strip_suffix_ignore_case_rejects_splits_inside_a_character() {
    assert_eq!(strip_suffix_ignore_case("aé", "x"), None);
}

#[test]
fn without_name_suffix_removes_the_suffix() {
    assert_eq!(
        without_name_suffix(Path::new("mods/Plugin.dll.DISABLED"), ".disabled"),
        Some(Path::new("mods/Plugin.dll").to_path_buf())
    );
}

#[test]
fn without_name_suffix_refuses_to_leave_an_empty_name() {
    assert_eq!(
        without_name_suffix(Path::new("mods/.disabled"), ".disabled"),
        None
    );
}

#[test]
fn rename_moves_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let from = write_file(dir.path(), "a.dll", b"a");
    let to = dir.path().join("b.dll");
    rename(&from, &to).unwrap();
    assert_eq!(file_names(dir.path()), ["b.dll"]);
}

#[test]
fn rename_refuses_to_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let from = write_file(dir.path(), "a.dll", b"a");
    let to = write_file(dir.path(), "b.dll", b"b");
    let error = rename(&from, &to).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Conflict(name) if name == "b.dll"));
    assert_eq!(fs::read(&to).unwrap(), b"b");
}

#[test]
fn write_atomically_creates_parents_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested/settings.toml");
    write_atomically(&path, "first").unwrap();
    write_atomically(&path, "second").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "second");
    assert_eq!(file_names(&dir.path().join("nested")), ["settings.toml"]);
}

#[test]
fn list_dir_sorts_ignoring_case() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["beta", "Alpha", "gamma"] {
        write_file(dir.path(), name, b"");
    }
    let names = list_dir(dir.path())
        .unwrap()
        .iter()
        .map(|path| entry_name(path))
        .collect::<Vec<_>>();
    assert_eq!(names, ["Alpha", "beta", "gamma"]);
}

#[test]
fn list_dir_reports_missing_directories() {
    let dir = tempfile::tempdir().unwrap();
    let error = list_dir(&dir.path().join("missing")).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Io { action: "read", .. }));
}

#[test]
fn modified_at_is_none_for_missing_files() {
    let dir = tempfile::tempdir().unwrap();
    assert!(modified_at(&dir.path().join("missing")).is_none());
    assert!(modified_at(&write_file(dir.path(), "present", b"")).is_some());
}
