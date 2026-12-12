use crate::core::config_focus_props::ConfigFocusProps;
use crate::core::test_support::write_file;
use crate::mods::configurator::config_file_props::ConfigFileProps;
use crate::mods::configurator::parser::parse_config;
use crate::mods::configurator::plugin_link::find_config_index;
use std::path::{Path, PathBuf};

const GUID: &str = "com.example.camera";

fn config(path: &str, guid: Option<&str>) -> ConfigFileProps {
    let header = guid
        .map(|guid| format!("## Plugin GUID: {guid}\n"))
        .unwrap_or_default();
    parse_config(Path::new(path), &header, None)
}

fn plugin_binary(guid: &str) -> Vec<u8> {
    let mut binary = b"MZ\0\0garbage".to_vec();
    binary.extend_from_slice(&[0x01, 0x00, guid.len() as u8]);
    binary.extend_from_slice(guid.as_bytes());
    binary.extend_from_slice(b"\0\0tail");
    binary
}

fn focus(mod_name: &str, plugin_files: Vec<PathBuf>) -> ConfigFocusProps {
    ConfigFocusProps {
        mod_name: mod_name.to_owned(),
        plugin_files,
    }
}

#[test]
fn matches_the_guid_declared_in_the_plugin() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = write_file(dir.path(), "Unrelated.dll", &plugin_binary(GUID));
    let files = [
        config("config/Unrelated.cfg", None),
        config("config/camera.cfg", Some(GUID)),
    ];
    assert_eq!(
        find_config_index(&files, &focus("Unrelated", vec![plugin])),
        Some(1)
    );
}

#[test]
fn ignores_guids_without_the_attribute_prolog() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = write_file(dir.path(), "Camera.dll", GUID.as_bytes());
    let files = [config("config/other.cfg", Some(GUID))];
    assert_eq!(
        find_config_index(&files, &focus("Camera", vec![plugin])),
        None
    );
}

#[test]
fn falls_back_to_the_mod_name() {
    let files = [
        config("config/a.cfg", None),
        config("config/CAMERA.cfg", None),
    ];
    assert_eq!(
        find_config_index(&files, &focus("camera", Vec::new())),
        Some(1)
    );
}

#[test]
fn falls_back_to_the_plugin_file_name() {
    let files = [config("config/camera.cfg", None)];
    let plugin = PathBuf::from("missing/Camera.dll.disabled");
    assert_eq!(
        find_config_index(&files, &focus("Pack", vec![plugin])),
        Some(0)
    );
}

#[test]
fn finds_nothing_without_a_link() {
    let files = [config("config/camera.cfg", Some(GUID))];
    assert_eq!(find_config_index(&files, &focus("Map", Vec::new())), None);
}
