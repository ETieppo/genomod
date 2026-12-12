use crate::core::app_error::AppErrorEnum;
use crate::core::game_profile_props::GameProfileProps;
use crate::core::test_support::test_profile;
use crate::mods::profile::service::validate;

fn validation_message(profile: &GameProfileProps) -> String {
    match validate(profile) {
        Err(AppErrorEnum::Validation(message)) => message,
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[test]
fn accepts_the_bepinex_defaults() {
    assert!(validate(&test_profile()).is_ok());
}

#[test]
fn accepts_current_dir_components() {
    let profile = GameProfileProps {
        mods_relative_dir: "./Mods".to_owned(),
        ..test_profile()
    };
    assert!(validate(&profile).is_ok());
}

#[test]
fn rejects_dirs_outside_the_game_folder() {
    for dir in ["", "  ", "../Mods", "BepInEx/../../Mods", "/opt/Mods"] {
        let profile = GameProfileProps {
            mods_relative_dir: dir.to_owned(),
            ..test_profile()
        };
        assert!(
            validation_message(&profile).starts_with("Mods folder"),
            "{dir:?}"
        );
    }
}

#[test]
fn rejects_a_log_path_outside_the_game_folder() {
    let profile = GameProfileProps {
        log_relative_path: "../log.txt".to_owned(),
        ..test_profile()
    };
    assert!(validation_message(&profile).starts_with("Log file"));
}

#[test]
fn rejects_extensions_with_dots_or_symbols() {
    for extension in ["", ".dll", "d-ll"] {
        let profile = GameProfileProps {
            plugin_extension: extension.to_owned(),
            ..test_profile()
        };
        assert!(
            validation_message(&profile).starts_with("Plugin extension"),
            "{extension:?}"
        );
    }
}

#[test]
fn rejects_malformed_disabled_suffixes() {
    for suffix in ["", ".", "disabled", ".off/x", ".off\\x"] {
        let profile = GameProfileProps {
            disabled_suffix: suffix.to_owned(),
            ..test_profile()
        };
        assert!(
            validation_message(&profile).starts_with("Disabled suffix"),
            "{suffix:?}"
        );
    }
}
