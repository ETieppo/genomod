#[derive(Clone, Debug, PartialEq)]
pub enum SettingTypeEnum {
    Boolean,
    Integer { min: i64, max: i64, bounded: bool },
    Float { min: f64, max: f64, bounded: bool },
    Text,
    Choice(Vec<String>),
    Flags(Vec<String>),
}

impl SettingTypeEnum {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Boolean => "BOOL",
            Self::Integer { .. } => "INTEGER",
            Self::Float { .. } => "DECIMAL",
            Self::Text => "TEXT",
            Self::Choice(_) => "CHOICE",
            Self::Flags(_) => "FLAGS",
        }
    }
}
