use std::path::PathBuf;
use std::time::SystemTime;

use crate::mods::configurator::config_field_props::ConfigFieldProps;

#[derive(Clone, Debug)]
pub struct ConfigFileProps {
	pub path:               PathBuf,
	pub title:              String,
	pub guid:               Option<String>,
	pub lines:              Vec<String>,
	pub line_ending:        &'static str,
	pub trailing_newline:   bool,
	pub loaded_modified_at: Option<SystemTime>,
	pub fields:             Vec<ConfigFieldProps>,
}

impl ConfigFileProps {
	pub fn dirty_count(&self) -> usize { self.fields.iter().filter(|field| field.is_dirty()).count() }

	pub fn revert(&mut self) {
		for field in &mut self.fields {
			field.current = field.original.clone();
		}
	}
}
