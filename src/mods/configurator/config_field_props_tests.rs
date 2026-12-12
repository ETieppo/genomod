use crate::mods::configurator::config_field_props::ConfigFieldProps;
use crate::mods::configurator::enums::setting_type_enum::SettingTypeEnum;
use crate::mods::configurator::enums::setting_value_enum::SettingValueEnum;
use crate::mods::configurator::test_fixtures::string_list;

fn field(setting_type: SettingTypeEnum, value: SettingValueEnum) -> ConfigFieldProps {
    ConfigFieldProps {
        section: "Section".to_owned(),
        key: "Key".to_owned(),
        description: String::new(),
        type_name: "Type".to_owned(),
        setting_type,
        default_value: None,
        line_index: 0,
        original: value.clone(),
        current: value,
        has_unrecognized_value: false,
    }
}

#[test]
fn is_dirty_tracks_edits() {
    let mut boolean = field(SettingTypeEnum::Boolean, SettingValueEnum::Boolean(true));
    assert!(!boolean.is_dirty());
    boolean.current = SettingValueEnum::Boolean(false);
    assert!(boolean.is_dirty());
}

#[test]
fn reset_to_default_restores_the_default() {
    let mut integer = field(
        SettingTypeEnum::Integer {
            min: 0,
            max: 9,
            bounded: true,
        },
        SettingValueEnum::Integer(5),
    );
    integer.default_value = Some(SettingValueEnum::Integer(1));
    assert!(integer.differs_from_default());
    integer.reset_to_default();
    assert_eq!(integer.current, SettingValueEnum::Integer(1));
    assert!(!integer.differs_from_default());
}

#[test]
fn reset_to_default_keeps_the_value_without_a_default() {
    let mut text = field(
        SettingTypeEnum::Text,
        SettingValueEnum::Text("kept".to_owned()),
    );
    text.reset_to_default();
    assert_eq!(text.current, SettingValueEnum::Text("kept".to_owned()));
    assert!(!text.differs_from_default());
}

#[test]
fn serialized_line_rounds_floats() {
    let float = field(
        SettingTypeEnum::Float {
            min: 0.0,
            max: 1.0,
            bounded: true,
        },
        SettingValueEnum::Float(0.1 + 0.2),
    );
    assert_eq!(float.serialized_line(), "Key = 0.3");
}

#[test]
fn serialized_line_joins_flags() {
    let selected = field(
        SettingTypeEnum::Flags(string_list(&["A", "B"])),
        SettingValueEnum::Flags(string_list(&["A", "B"])),
    );
    assert_eq!(selected.serialized_line(), "Key = A, B");
}

#[test]
fn serialized_line_writes_none_for_empty_flags_when_declared() {
    let with_none = field(
        SettingTypeEnum::Flags(string_list(&["None", "A"])),
        SettingValueEnum::Flags(Vec::new()),
    );
    let without_none = field(
        SettingTypeEnum::Flags(string_list(&["A"])),
        SettingValueEnum::Flags(Vec::new()),
    );
    assert_eq!(with_none.serialized_line(), "Key = None");
    assert_eq!(without_none.serialized_line(), "Key = ");
}
