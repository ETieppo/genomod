use crate::core::game_profile_props::GameProfileProps;

#[derive(Default)]
pub struct ProfileStateProps {
    pub draft: Option<GameProfileProps>,
}
