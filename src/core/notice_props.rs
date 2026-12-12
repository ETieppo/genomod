use std::time::Instant;

use crate::core::enums::notice_action_enum::NoticeActionEnum;
use crate::core::enums::notice_level_enum::NoticeLevelEnum;

#[derive(Clone, Debug)]
pub struct NoticeProps {
	pub level:      NoticeLevelEnum,
	pub message:    String,
	pub action:     Option<NoticeActionEnum>,
	pub created_at: Instant,
}
