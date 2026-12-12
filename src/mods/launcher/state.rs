use std::time::Instant;

use sysinfo::Pid;
use sysinfo::System;

use crate::mods::launcher::enums::launch_phase_enum::LaunchPhaseEnum;

#[derive(Default)]
pub struct LauncherStateProps {
	pub app_id:                   Option<u32>,
	pub phase:                    LaunchPhaseEnum,
	pub running_pids:             Vec<Pid>,
	pub last_checked_at:          Option<Instant>,
	pub system:                   Option<System>,
	pub is_detection_unavailable: bool,
}
