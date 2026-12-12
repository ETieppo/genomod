use crate::core::app_error::AppErrorEnum;
use crate::core::test_support::write_file;
use crate::mods::configurator::enums::setting_value_enum::SettingValueEnum;
use crate::mods::configurator::service::{load_config_file, load_config_files, save_config_file};
use crate::mods::configurator::test_fixtures::SAMPLE_CONFIG;
use std::fs;

#[test]
fn load_config_files_reads_matching_extensions_sorted_by_title() {
    let dir = tempfile::tempdir().unwrap();
    write_file(dir.path(), "zeta.cfg", SAMPLE_CONFIG.as_bytes());
    write_file(dir.path(), "alpha.CFG", b"[A]\nKey = 1\n");
    write_file(dir.path(), "notes.txt", b"[A]\nKey = 1\n");
    write_file(dir.path(), "folder.cfg/inner.cfg", b"");
    let titles = load_config_files(dir.path(), "cfg")
        .unwrap()
        .into_iter()
        .map(|file| file.title)
        .collect::<Vec<_>>();
    assert_eq!(titles, ["alpha", "Better Camera"]);
}

#[test]
fn save_config_file_rewrites_only_edited_lines() {
    let dir = tempfile::tempdir().unwrap();
    let content = "# keep me\r\n[A]\r\n# Setting type: Int32\r\nFirst = 1\r\n# Setting type: Boolean\r\nSecond = true";
    let path = write_file(dir.path(), "plugin.cfg", content.as_bytes());
    let mut file = load_config_file(&path).unwrap();
    file.fields[0].current = SettingValueEnum::Integer(9);
    assert_eq!(file.dirty_count(), 1);
    save_config_file(&mut file).unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        content.replace("First = 1", "First = 9")
    );
    assert_eq!(file.dirty_count(), 0);
    assert_eq!(file.fields[0].original, SettingValueEnum::Integer(9));
}

#[test]
fn save_config_file_keeps_the_trailing_newline() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_file(dir.path(), "plugin.cfg", b"[A]\nKey = a\n");
    let mut file = load_config_file(&path).unwrap();
    file.fields[0].current = SettingValueEnum::Text("b".to_owned());
    save_config_file(&mut file).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "[A]\nKey = b\n");
}

#[test]
fn save_config_file_refuses_files_changed_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_file(dir.path(), "plugin.cfg", b"[A]\nKey = a\n");
    let mut file = load_config_file(&path).unwrap();
    file.loaded_modified_at = None;
    file.fields[0].current = SettingValueEnum::Text("b".to_owned());
    let error = save_config_file(&mut file).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Validation(_)));
    assert_eq!(fs::read_to_string(&path).unwrap(), "[A]\nKey = a\n");
}

#[test]
fn revert_discards_edits() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_file(dir.path(), "plugin.cfg", b"[A]\nKey = a\n");
    let mut file = load_config_file(&path).unwrap();
    file.fields[0].current = SettingValueEnum::Text("b".to_owned());
    file.revert();
    assert_eq!(file.dirty_count(), 0);
}
