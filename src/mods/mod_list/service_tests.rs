use crate::core::app_error::AppErrorEnum;
use crate::core::test_support::{file_names, test_profile, write_file};
use crate::mods::mod_list::enums::mod_kind_enum::ModKindEnum;
use crate::mods::mod_list::enums::mod_state_enum::ModStateEnum;
use crate::mods::mod_list::mod_entry_props::ModEntryProps;
use crate::mods::mod_list::service::{scan_mods, set_enabled};
use std::fs;
use std::path::Path;

fn entry<'a>(entries: &'a [ModEntryProps], display_name: &str) -> &'a ModEntryProps {
    entries
        .iter()
        .find(|entry| entry.display_name == display_name)
        .unwrap_or_else(|| panic!("mod {display_name} not scanned"))
}

fn scan(dir: &Path) -> Vec<ModEntryProps> {
    scan_mods(dir, &test_profile()).unwrap()
}

#[test]
fn scan_mods_lists_plugins_and_folders_only() {
    let dir = tempfile::tempdir().unwrap();
    write_file(dir.path(), "Camera.dll", b"");
    write_file(dir.path(), "Map.DLL.disabled", b"");
    write_file(dir.path(), "readme.txt", b"");
    write_file(dir.path(), "notes.txt.disabled", b"");
    let entries = scan(dir.path());
    let summary = entries
        .iter()
        .map(|entry| (entry.display_name.as_str(), entry.kind, entry.state))
        .collect::<Vec<_>>();
    assert_eq!(
        summary,
        [
            ("Camera", ModKindEnum::Plugin, ModStateEnum::Enabled),
            ("Map", ModKindEnum::Plugin, ModStateEnum::Disabled),
        ]
    );
}

#[test]
fn scan_mods_aggregates_folder_states() {
    let dir = tempfile::tempdir().unwrap();
    write_file(dir.path(), "Mixed/a.dll", b"");
    write_file(dir.path(), "Mixed/nested/b.dll.disabled", b"");
    write_file(dir.path(), "Off/a.dll.disabled", b"");
    write_file(dir.path(), "Assets/texture.png", b"");
    let entries = scan(dir.path());
    assert_eq!(entry(&entries, "Mixed").state, ModStateEnum::Enabled);
    assert_eq!(entry(&entries, "Mixed").plugin_files.len(), 2);
    assert_eq!(entry(&entries, "Off").state, ModStateEnum::Disabled);
    assert_eq!(entry(&entries, "Assets").state, ModStateEnum::Empty);
    assert!(
        entries
            .iter()
            .all(|entry| entry.kind == ModKindEnum::Folder)
    );
}

#[test]
fn scan_mods_reports_a_missing_mods_dir() {
    let dir = tempfile::tempdir().unwrap();
    let error = scan_mods(&dir.path().join("missing"), &test_profile()).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Io { .. }));
}

#[test]
fn set_enabled_toggles_a_plugin_file() {
    let dir = tempfile::tempdir().unwrap();
    write_file(dir.path(), "Camera.dll", b"");
    set_enabled(entry(&scan(dir.path()), "Camera"), false, &test_profile()).unwrap();
    assert_eq!(file_names(dir.path()), ["Camera.dll.disabled"]);
    set_enabled(entry(&scan(dir.path()), "Camera"), true, &test_profile()).unwrap();
    assert_eq!(file_names(dir.path()), ["Camera.dll"]);
}

#[test]
fn set_enabled_toggles_every_plugin_in_a_folder() {
    let dir = tempfile::tempdir().unwrap();
    write_file(dir.path(), "Pack/a.dll", b"");
    write_file(dir.path(), "Pack/nested/b.dll.disabled", b"");
    write_file(dir.path(), "Pack/readme.txt", b"");
    set_enabled(entry(&scan(dir.path()), "Pack"), false, &test_profile()).unwrap();
    assert_eq!(
        file_names(&dir.path().join("Pack")),
        ["a.dll.disabled", "nested", "readme.txt"]
    );
    assert_eq!(
        file_names(&dir.path().join("Pack/nested")),
        ["b.dll.disabled"]
    );
    set_enabled(entry(&scan(dir.path()), "Pack"), true, &test_profile()).unwrap();
    assert_eq!(
        file_names(&dir.path().join("Pack")),
        ["a.dll", "nested", "readme.txt"]
    );
    assert_eq!(file_names(&dir.path().join("Pack/nested")), ["b.dll"]);
}

#[test]
fn set_enabled_refuses_to_overwrite_an_existing_plugin() {
    let dir = tempfile::tempdir().unwrap();
    write_file(dir.path(), "Camera.dll", b"enabled");
    write_file(dir.path(), "Camera.dll.disabled", b"disabled");
    let entries = scan(dir.path());
    let disabled = entries
        .iter()
        .find(|entry| entry.state == ModStateEnum::Disabled)
        .unwrap();
    let error = set_enabled(disabled, true, &test_profile()).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Conflict(name) if name == "Camera.dll"));
    assert_eq!(fs::read(dir.path().join("Camera.dll")).unwrap(), b"enabled");
}
