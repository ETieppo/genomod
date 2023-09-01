use crate::mods::configurator::enums::setting_type_enum::SettingTypeEnum;
use crate::mods::configurator::enums::setting_value_enum::SettingValueEnum;

const EMPTY_FLAGS_VALUE: &str = "None";

#[derive(Clone, Debug)]
pub struct ConfigFieldProps {
    pub section: String,
    pub key: String,
    pub description: String,
    pub type_name: String,
    pub setting_type: SettingTypeEnum,
    pub default_value: Option<SettingValueEnum>,
    pub line_index: usize,
    pub original: SettingValueEnum,
    pub current: SettingValueEnum,
    pub has_unrecognized_value: bool,
}

impl ConfigFieldProps {
    pub fn is_dirty(&self) -> bool {
        self.current != self.original
    }

    pub fn differs_from_default(&self) -> bool {
        self.default_value
            .as_ref()
            .is_some_and(|default| *default != self.current)
    }

    pub fn reset_to_default(&mut self) {
        if let Some(default) = &self.default_value {
            self.current = default.clone();
        }
    }

    pub fn serialized_line(&self) -> String {
        let value = match (&self.current, &self.setting_type) {
            (SettingValueEnum::Flags(selected), SettingTypeEnum::Flags(options))
                if selected.is_empty()
                    && options.iter().any(|option| option == EMPTY_FLAGS_VALUE) =>
            {
                EMPTY_FLAGS_VALUE.to_owned()
            }
            (value, _) => value.to_config_string(),
        };
        format!("{} = {}", self.key, value)
    }
}
