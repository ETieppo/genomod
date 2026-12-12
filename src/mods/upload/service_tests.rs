use crate::core::app_error::AppErrorEnum;
use crate::core::test_support::{file_names, test_profile, write_file};
use crate::mods::upload::service::install;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

fn write_archive(path: &Path, entries: &[(&str, &[u8])]) {
    let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, contents) in entries {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(contents).unwrap();
    }
    writer.finish().unwrap();
}

fn workspace() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    let mods = dir.path().join("game/BepInEx/plugins");
    fs::create_dir_all(&source).unwrap();
    (dir, source, mods)
}

#[test]
fn installs_a_plugin_file_creating_the_mods_dir() {
    let (_dir, source, mods) = workspace();
    let plugin = write_file(&source, "Camera.DLL", b"binary");
    assert_eq!(
        install(&plugin, &mods, &test_profile()).unwrap(),
        "Camera.DLL"
    );
    assert_eq!(fs::read(mods.join("Camera.DLL")).unwrap(), b"binary");
}

#[test]
fn installs_a_folder_recursively() {
    let (_dir, source, mods) = workspace();
    write_file(&source, "Pack/a.dll", b"a");
    write_file(&source, "Pack/assets/b.png", b"b");
    assert_eq!(
        install(&source.join("Pack"), &mods, &test_profile()).unwrap(),
        "Pack"
    );
    assert_eq!(fs::read(mods.join("Pack/a.dll")).unwrap(), b"a");
    assert_eq!(fs::read(mods.join("Pack/assets/b.png")).unwrap(), b"b");
}

#[test]
fn extracts_an_archive_into_a_folder_named_after_it() {
    let (_dir, source, mods) = workspace();
    let archive = source.join("Pack.zip");
    write_archive(&archive, &[("a.dll", b"a"), ("nested/b.dll", b"b")]);
    assert_eq!(install(&archive, &mods, &test_profile()).unwrap(), "Pack");
    assert_eq!(file_names(&mods.join("Pack")), ["a.dll", "nested"]);
    assert_eq!(fs::read(mods.join("Pack/nested/b.dll")).unwrap(), b"b");
}

#[test]
fn rejects_an_invalid_archive() {
    let (_dir, source, mods) = workspace();
    let archive = write_file(&source, "Broken.zip", b"not a zip");
    let error = install(&archive, &mods, &test_profile()).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Archive { .. }));
}

#[test]
fn rejects_unsupported_files() {
    let (_dir, source, mods) = workspace();
    let readme = write_file(&source, "readme.txt", b"");
    let error = install(&readme, &mods, &test_profile()).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Validation(_)));
    assert!(!mods.exists());
}

#[test]
fn refuses_to_replace_an_installed_mod() {
    let (_dir, source, mods) = workspace();
    let plugin = write_file(&source, "Camera.dll", b"new");
    write_file(&mods, "Camera.dll", b"old");
    let error = install(&plugin, &mods, &test_profile()).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Conflict(name) if name == "Camera.dll"));
    assert_eq!(fs::read(mods.join("Camera.dll")).unwrap(), b"old");
}

#[test]
fn refuses_to_replace_a_disabled_mod() {
    let (_dir, source, mods) = workspace();
    let plugin = write_file(&source, "Camera.dll", b"new");
    write_file(&mods, "Camera.dll.disabled", b"old");
    let error = install(&plugin, &mods, &test_profile()).unwrap_err();
    assert!(matches!(error, AppErrorEnum::Conflict(_)));
}
