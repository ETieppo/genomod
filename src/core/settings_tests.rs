use crate::core::enums::workspace_tab_enum::WorkspaceTabEnum;
use crate::core::game_profile_props::GameProfileProps;
use crate::core::settings::SettingsProps;

const APP_ID: u32 = 7;

fn custom_profile() -> GameProfileProps {
    GameProfileProps {
        mods_relative_dir: "Mods".to_owned(),
        ..GameProfileProps::bepinex(APP_ID)
    }
}

#[test]
fn profile_for_falls_back_to_bepinex() {
    let settings = SettingsProps::default();
    assert_eq!(
        settings.profile_for(APP_ID),
        GameProfileProps::bepinex(APP_ID)
    );
    assert!(!settings.has_custom_profile(APP_ID));
}

#[test]
fn upsert_profile_adds_then_replaces() {
    let mut settings = SettingsProps::default();
    settings.upsert_profile(GameProfileProps::bepinex(APP_ID));
    settings.upsert_profile(custom_profile());
    assert_eq!(settings.profiles, [custom_profile()]);
    assert_eq!(settings.profile_for(APP_ID), custom_profile());
    assert!(settings.has_custom_profile(APP_ID));
}

#[test]
fn settings_round_trip_through_toml() {
    let mut settings = SettingsProps {
        selected_app_id: Some(APP_ID),
        active_tab: WorkspaceTabEnum::Config,
        profiles: Vec::new(),
    };
    settings.upsert_profile(custom_profile());
    let restored: SettingsProps =
        toml::from_str(&toml::to_string_pretty(&settings).unwrap()).unwrap();
    assert_eq!(restored.selected_app_id, Some(APP_ID));
    assert_eq!(restored.active_tab, WorkspaceTabEnum::Config);
    assert_eq!(restored.profiles, [custom_profile()]);
}

#[test]
fn settings_without_optional_keys_use_defaults() {
    let restored: SettingsProps = toml::from_str(
        r#"
        [[profiles]]
        app_id = 7
        mods_relative_dir = "BepInEx/plugins"
        plugin_extension = "dll"
        disabled_suffix = ".disabled"
        config_relative_dir = "BepInEx/config"
        config_extension = "cfg"
        "#,
    )
    .unwrap();
    assert_eq!(restored.selected_app_id, None);
    assert_eq!(restored.active_tab, WorkspaceTabEnum::Mods);
    assert_eq!(restored.profiles, [GameProfileProps::bepinex(APP_ID)]);
}
