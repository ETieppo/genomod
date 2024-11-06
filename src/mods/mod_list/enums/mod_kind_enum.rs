use egui_phosphor::regular as icon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModKindEnum {
    Plugin,
    Folder,
}

impl ModKindEnum {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Plugin => icon::FILE_CODE,
            Self::Folder => icon::FOLDER,
        }
    }
}
