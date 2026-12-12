use crate::mods::configurator::config_field_props::ConfigFieldProps;
use crate::mods::configurator::config_file_props::ConfigFileProps;
use crate::mods::configurator::enums::setting_type_enum::SettingTypeEnum;
use crate::mods::configurator::enums::setting_value_enum::SettingValueEnum;
use crate::mods::configurator::parser::{parse_config, parse_value};
use crate::mods::configurator::test_fixtures::{SAMPLE_CONFIG, string_list};
use std::path::Path;

fn sample() -> ConfigFileProps {
    parse_config(Path::new("config/camera.cfg"), SAMPLE_CONFIG, None)
}

fn field<'a>(file: &'a ConfigFileProps, key: &str) -> &'a ConfigFieldProps {
    file.fields
        .iter()
        .find(|field| field.key == key)
        .unwrap_or_else(|| panic!("field {key} not parsed"))
}

#[test]
fn reads_the_plugin_header() {
    let file = sample();
    assert_eq!(file.title, "Better Camera");
    assert_eq!(file.guid.as_deref(), Some("com.example.bettercamera"));
}

#[test]
fn falls_back_to_the_file_stem_without_a_header() {
    let file = parse_config(Path::new("config/plain.cfg"), "[A]\nKey = 1\n", None);
    assert_eq!(file.title, "plain");
    assert_eq!(file.guid, None);
}

#[test]
fn keeps_titles_whose_suffix_is_not_a_version() {
    let file = parse_config(
        Path::new("x.cfg"),
        "## Settings file was created by plugin Mod vNext\n",
        None,
    );
    assert_eq!(file.title, "Mod vNext");
}

#[test]
fn parses_every_field_with_its_section_and_line() {
    let file = sample();
    let keys = file
        .fields
        .iter()
        .map(|field| (field.section.as_str(), field.key.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(
        keys,
        [
            ("Camera", "FieldOfView"),
            ("Camera", "ShakeEnabled"),
            ("Camera", "SmoothingFrames"),
            ("Display", "Quality"),
            ("Display", "Hud"),
            ("Display", "Opacity"),
            ("Display", "Nickname"),
        ]
    );
    let field_of_view = field(&file, "FieldOfView");
    assert_eq!(file.lines[field_of_view.line_index], "FieldOfView = 75.5");
}

#[test]
fn parses_bounded_floats_with_description_and_default() {
    let file = sample();
    let field_of_view = field(&file, "FieldOfView");
    assert_eq!(
        field_of_view.setting_type,
        SettingTypeEnum::Float {
            min: 30.0,
            max: 120.0,
            bounded: true
        }
    );
    assert_eq!(
        field_of_view.description,
        "Field of view in degrees\nApplies after restart"
    );
    assert_eq!(field_of_view.original, SettingValueEnum::Float(75.5));
    assert_eq!(
        field_of_view.default_value,
        Some(SettingValueEnum::Float(90.0))
    );
    assert!(!field_of_view.is_dirty());
}

#[test]
fn parses_booleans_ignoring_case() {
    let file = sample();
    let shake = field(&file, "ShakeEnabled");
    assert_eq!(shake.setting_type, SettingTypeEnum::Boolean);
    assert_eq!(shake.original, SettingValueEnum::Boolean(false));
    assert_eq!(shake.default_value, Some(SettingValueEnum::Boolean(true)));
}

#[test]
fn uses_natural_bounds_for_unbounded_integers() {
    let file = sample();
    assert_eq!(
        field(&file, "SmoothingFrames").setting_type,
        SettingTypeEnum::Integer {
            min: i32::MIN.into(),
            max: i32::MAX.into(),
            bounded: false
        }
    );
}

#[test]
fn canonicalizes_choices() {
    let file = sample();
    let quality = field(&file, "Quality");
    assert_eq!(
        quality.setting_type,
        SettingTypeEnum::Choice(string_list(&["Low", "Medium", "High"]))
    );
    assert_eq!(
        quality.original,
        SettingValueEnum::Choice("High".to_owned())
    );
}

#[test]
fn parses_flags() {
    let file = sample();
    let hud = field(&file, "Hud");
    assert_eq!(
        hud.setting_type,
        SettingTypeEnum::Flags(string_list(&["None", "Health", "Map", "Compass"]))
    );
    assert_eq!(
        hud.original,
        SettingValueEnum::Flags(string_list(&["Health", "Compass"]))
    );
    assert_eq!(
        hud.default_value,
        Some(SettingValueEnum::Flags(string_list(&["Health", "Map"])))
    );
}

#[test]
fn degrades_unparsable_values_to_text() {
    let file = sample();
    let opacity = field(&file, "Opacity");
    assert_eq!(opacity.setting_type, SettingTypeEnum::Text);
    assert_eq!(opacity.type_name, "Byte");
    assert_eq!(opacity.original, SettingValueEnum::Text("lots".to_owned()));
    assert!(opacity.has_unrecognized_value);
}

#[test]
fn treats_unknown_types_as_text() {
    let file = sample();
    let nickname = field(&file, "Nickname");
    assert_eq!(nickname.setting_type, SettingTypeEnum::Text);
    assert_eq!(
        nickname.original,
        SettingValueEnum::Text("Hornet".to_owned())
    );
    assert!(!nickname.has_unrecognized_value);
}

#[test]
fn ignores_assignments_outside_sections() {
    let file = parse_config(Path::new("x.cfg"), "Orphan = 1\n[A]\nKey = 2\n", None);
    assert_eq!(file.fields.len(), 1);
    assert_eq!(file.fields[0].key, "Key");
}

#[test]
fn detects_line_endings_and_trailing_newline() {
    let unix = sample();
    assert_eq!(unix.line_ending, "\n");
    assert!(unix.trailing_newline);
    let windows = parse_config(Path::new("x.cfg"), "[A]\r\nKey = 1", None);
    assert_eq!(windows.line_ending, "\r\n");
    assert!(!windows.trailing_newline);
}

#[test]
fn parse_value_rejects_values_outside_the_type() {
    let integer = SettingTypeEnum::Integer {
        min: 0,
        max: 10,
        bounded: true,
    };
    let float = SettingTypeEnum::Float {
        min: 0.0,
        max: 1.0,
        bounded: true,
    };
    let choice = SettingTypeEnum::Choice(string_list(&["On", "Off"]));
    let flags = SettingTypeEnum::Flags(string_list(&["A", "B"]));
    assert_eq!(parse_value(&integer, "1.5"), None);
    assert_eq!(parse_value(&float, "NaN"), None);
    assert_eq!(parse_value(&float, "inf"), None);
    assert_eq!(parse_value(&choice, "Maybe"), None);
    assert_eq!(parse_value(&flags, "A, C"), None);
    assert_eq!(
        parse_value(&flags, ""),
        Some(SettingValueEnum::Flags(Vec::new()))
    );
}
