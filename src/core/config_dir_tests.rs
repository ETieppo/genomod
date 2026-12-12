use crate::core::config_dir::xdg_config_home;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

fn home() -> Option<PathBuf> {
    Some(PathBuf::from("/home/user"))
}

#[test]
fn uses_an_absolute_xdg_config_home() {
    assert_eq!(
        xdg_config_home(Some(OsString::from("/custom/config")), home()).as_deref(),
        Some(Path::new("/custom/config"))
    );
}

#[test]
fn falls_back_to_dot_config_in_home() {
    assert_eq!(
        xdg_config_home(None, home()).as_deref(),
        Some(Path::new("/home/user/.config"))
    );
}

#[test]
fn ignores_empty_or_relative_xdg_config_home() {
    for value in ["", "relative/config"] {
        assert_eq!(
            xdg_config_home(Some(OsString::from(value)), home()).as_deref(),
            Some(Path::new("/home/user/.config")),
            "{value:?}"
        );
    }
}

#[test]
fn has_no_root_without_a_home() {
    assert_eq!(xdg_config_home(None, None), None);
}
