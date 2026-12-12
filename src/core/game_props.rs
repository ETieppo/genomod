use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct GameProps {
	pub app_id:      u32,
	pub name:        String,
	pub install_dir: PathBuf,
}
