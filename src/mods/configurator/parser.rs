use crate::mods::configurator::config_field_props::ConfigFieldProps;
use crate::mods::configurator::config_file_props::ConfigFileProps;
use crate::mods::configurator::enums::setting_type_enum::SettingTypeEnum;
use crate::mods::configurator::enums::setting_value_enum::SettingValueEnum;
use std::path::Path;
use std::time::SystemTime;

const DESCRIPTION_PREFIX: &str = "##";
const TYPE_PREFIX: &str = "# Setting type:";
const DEFAULT_PREFIX: &str = "# Default value:";
const RANGE_PREFIX: &str = "# Acceptable value range:";
const OPTIONS_PREFIX: &str = "# Acceptable values:";
const FLAGS_MARKER: &str = "# Multiple values can be set";
const TITLE_PREFIX: &str = "Settings file was created by plugin ";
const GUID_PREFIX: &str = "Plugin GUID:";
const UNKNOWN_TYPE_NAME: &str = "Unknown";

#[derive(Default)]
struct PendingMetadataProps {
    description: Vec<String>,
    type_name: Option<String>,
    default_raw: Option<String>,
    range: Option<(f64, f64)>,
    options: Option<Vec<String>>,
    is_flags: bool,
}

pub fn parse_config(
    path: &Path,
    content: &str,
    modified_at: Option<SystemTime>,
) -> ConfigFileProps {
    let lines = content.lines().map(str::to_owned).collect::<Vec<_>>();
    let mut title = None;
    let mut guid = None;
    let mut section: Option<String> = None;
    let mut pending = PendingMetadataProps::default();
    let mut fields = Vec::new();
    for (line_index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if let Some(name) = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = Some(name.to_owned());
            pending = PendingMetadataProps::default();
        } else if let Some(text) = trimmed.strip_prefix(DESCRIPTION_PREFIX) {
            let text = text.trim();
            match section {
                None if text.starts_with(TITLE_PREFIX) => title = Some(plugin_title(text)),
                None if text.starts_with(GUID_PREFIX) => {
                    guid = Some(text[GUID_PREFIX.len()..].trim().to_owned())
                }
                _ => pending.description.push(text.to_owned()),
            }
        } else if trimmed.starts_with('#') {
            read_metadata_line(trimmed, &mut pending);
        } else if let (Some(section), Some((key, value))) = (&section, trimmed.split_once('=')) {
            let metadata = std::mem::take(&mut pending);
            fields.push(build_field(
                section,
                key.trim(),
                value.trim(),
                line_index,
                metadata,
            ));
        }
    }
    ConfigFileProps {
        path: path.to_path_buf(),
        title: title.unwrap_or_else(|| file_stem(path)),
        guid,
        line_ending: if content.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        },
        trailing_newline: content.ends_with('\n'),
        loaded_modified_at: modified_at,
        lines,
        fields,
    }
}

fn read_metadata_line(line: &str, pending: &mut PendingMetadataProps) {
    if let Some(type_name) = line.strip_prefix(TYPE_PREFIX) {
        pending.type_name = Some(type_name.trim().to_owned());
    } else if let Some(default_raw) = line.strip_prefix(DEFAULT_PREFIX) {
        pending.default_raw = Some(default_raw.trim().to_owned());
    } else if let Some(range) = line.strip_prefix(RANGE_PREFIX) {
        pending.range = parse_range(range);
    } else if let Some(options) = line.strip_prefix(OPTIONS_PREFIX) {
        pending.options = Some(split_list(options));
    } else if line.starts_with(FLAGS_MARKER) {
        pending.is_flags = true;
    }
}

fn build_field(
    section: &str,
    key: &str,
    raw_value: &str,
    line_index: usize,
    metadata: PendingMetadataProps,
) -> ConfigFieldProps {
    let type_name = metadata
        .type_name
        .clone()
        .unwrap_or_else(|| UNKNOWN_TYPE_NAME.to_owned());
    let declared_type = setting_type_for(&type_name, &metadata);
    let (setting_type, original, has_unrecognized_value) =
        match parse_value(&declared_type, raw_value) {
            Some(value) => (declared_type, value, false),
            None => (
                SettingTypeEnum::Text,
                SettingValueEnum::Text(raw_value.to_owned()),
                true,
            ),
        };
    let default_value = metadata
        .default_raw
        .as_deref()
        .and_then(|default_raw| parse_value(&setting_type, default_raw));
    ConfigFieldProps {
        section: section.to_owned(),
        key: key.to_owned(),
        description: metadata.description.join("\n"),
        type_name,
        setting_type,
        default_value,
        line_index,
        current: original.clone(),
        original,
        has_unrecognized_value,
    }
}

fn setting_type_for(type_name: &str, metadata: &PendingMetadataProps) -> SettingTypeEnum {
    if let Some(options) = &metadata.options {
        return if metadata.is_flags {
            SettingTypeEnum::Flags(options.clone())
        } else {
            SettingTypeEnum::Choice(options.clone())
        };
    }
    if type_name == "Boolean" {
        return SettingTypeEnum::Boolean;
    }
    if let Some((natural_min, natural_max)) = integer_bounds(type_name) {
        let (min, max) = metadata
            .range
            .map(|(min, max)| (min as i64, max as i64))
            .unwrap_or((natural_min, natural_max));
        return SettingTypeEnum::Integer {
            min,
            max,
            bounded: metadata.range.is_some(),
        };
    }
    if matches!(type_name, "Single" | "Double" | "Decimal") {
        let (min, max) = metadata.range.unwrap_or((f64::MIN, f64::MAX));
        return SettingTypeEnum::Float {
            min,
            max,
            bounded: metadata.range.is_some(),
        };
    }
    SettingTypeEnum::Text
}

fn integer_bounds(type_name: &str) -> Option<(i64, i64)> {
    match type_name {
        "Byte" => Some((u8::MIN.into(), u8::MAX.into())),
        "SByte" => Some((i8::MIN.into(), i8::MAX.into())),
        "Int16" => Some((i16::MIN.into(), i16::MAX.into())),
        "UInt16" => Some((u16::MIN.into(), u16::MAX.into())),
        "Int32" => Some((i32::MIN.into(), i32::MAX.into())),
        "UInt32" => Some((u32::MIN.into(), u32::MAX.into())),
        "Int64" => Some((i64::MIN, i64::MAX)),
        "UInt64" => Some((0, i64::MAX)),
        _ => None,
    }
}

pub fn parse_value(setting_type: &SettingTypeEnum, raw: &str) -> Option<SettingValueEnum> {
    match setting_type {
        SettingTypeEnum::Boolean => raw
            .to_ascii_lowercase()
            .parse()
            .ok()
            .map(SettingValueEnum::Boolean),
        SettingTypeEnum::Integer { .. } => raw.parse().ok().map(SettingValueEnum::Integer),
        SettingTypeEnum::Float { .. } => raw
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .map(SettingValueEnum::Float),
        SettingTypeEnum::Text => Some(SettingValueEnum::Text(raw.to_owned())),
        SettingTypeEnum::Choice(options) => {
            canonical_option(options, raw).map(SettingValueEnum::Choice)
        }
        SettingTypeEnum::Flags(options) => split_list(raw)
            .iter()
            .map(|flag| canonical_option(options, flag))
            .collect::<Option<Vec<_>>>()
            .map(SettingValueEnum::Flags),
    }
}

fn canonical_option(options: &[String], raw: &str) -> Option<String> {
    options
        .iter()
        .find(|option| option.eq_ignore_ascii_case(raw.trim()))
        .cloned()
}

fn parse_range(text: &str) -> Option<(f64, f64)> {
    let (min, max) = text.trim().strip_prefix("From")?.split_once(" to ")?;
    Some((min.trim().parse().ok()?, max.trim().parse().ok()?))
}

fn split_list(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

fn plugin_title(header: &str) -> String {
    let name_and_version = header[TITLE_PREFIX.len()..].trim();
    match name_and_version.rsplit_once(" v") {
        Some((name, version))
            if version.starts_with(|character: char| character.is_ascii_digit()) =>
        {
            name.to_owned()
        }
        _ => name_and_version.to_owned(),
    }
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}
