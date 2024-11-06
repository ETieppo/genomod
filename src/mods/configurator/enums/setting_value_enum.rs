const FLOAT_PRECISION: f64 = 1_000_000.0;

#[derive(Clone, Debug, PartialEq)]
pub enum SettingValueEnum {
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Text(String),
    Choice(String),
    Flags(Vec<String>),
}

impl SettingValueEnum {
    pub fn to_config_string(&self) -> String {
        match self {
            Self::Boolean(value) => value.to_string(),
            Self::Integer(value) => value.to_string(),
            Self::Float(value) => ((value * FLOAT_PRECISION).round() / FLOAT_PRECISION).to_string(),
            Self::Text(value) | Self::Choice(value) => value.clone(),
            Self::Flags(values) => values.join(", "),
        }
    }
}
