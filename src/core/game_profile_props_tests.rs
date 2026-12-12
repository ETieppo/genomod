use crate::core::test_support::{TEST_APP_ID, test_game, test_profile};
use std::path::Path;

#[test]
fn bepinex_profile_resolves_paths_inside_the_install_dir() {
    let profile = test_profile();
    let game = test_game(TEST_APP_ID);
    assert_eq!(
        profile.mods_dir(&game),
        Path::new("steam/1/BepInEx/plugins")
    );
    assert_eq!(
        profile.config_dir(&game),
        Path::new("steam/1/BepInEx/config")
    );
    assert_eq!(
        profile.log_file(&game),
        Path::new("steam/1/BepInEx/LogOutput.log")
    );
}

#[test]
fn plugin_suffix_prefixes_the_extension_with_a_dot() {
    assert_eq!(test_profile().plugin_suffix(), ".dll");
}
