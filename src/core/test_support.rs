use crate::core::game_profile_props::GameProfileProps;
use crate::core::game_props::GameProps;
use std::fs;
use std::path::{Path, PathBuf};

pub const TEST_APP_ID: u32 = 1;

pub fn write_file(root: &Path, relative_path: &str, contents: &[u8]) -> PathBuf {
    let path = root.join(relative_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directories");
    }
    fs::write(&path, contents).expect("write test file");
    path
}

pub fn file_names(dir: &Path) -> Vec<String> {
    let mut names = fs::read_dir(dir)
        .expect("read test directory")
        .map(|entry| {
            entry
                .expect("directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect::<Vec<_>>();
    names.sort();
    names
}

pub fn test_profile() -> GameProfileProps {
    GameProfileProps::bepinex(TEST_APP_ID)
}

pub fn test_game(app_id: u32) -> GameProps {
    GameProps {
        app_id,
        name: format!("Game {app_id}"),
        install_dir: PathBuf::from(format!("steam/{app_id}")),
    }
}
