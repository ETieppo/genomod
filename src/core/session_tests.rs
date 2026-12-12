use crate::core::game_profile_props::{GameProfileProps, SILKSONG_APP_ID};
use crate::core::session::SessionProps;
use crate::core::settings::SettingsProps;
use crate::core::test_support::test_game;

const OTHER_APP_ID: u32 = 10;
const ANOTHER_APP_ID: u32 = 20;

fn session(selected_app_id: Option<u32>) -> SessionProps {
    SessionProps {
        games: Vec::new(),
        settings: SettingsProps {
            selected_app_id,
            ..SettingsProps::default()
        },
        notices: Vec::new(),
        mods_revision: 0,
        config_focus: None,
    }
}

#[test]
fn set_games_prefers_silksong_when_nothing_is_selected() {
    let mut session = session(None);
    session.set_games(vec![test_game(OTHER_APP_ID), test_game(SILKSONG_APP_ID)]);
    assert_eq!(session.settings.selected_app_id, Some(SILKSONG_APP_ID));
}

#[test]
fn set_games_falls_back_to_the_first_game() {
    let mut session = session(Some(ANOTHER_APP_ID));
    session.set_games(vec![test_game(OTHER_APP_ID)]);
    assert_eq!(session.settings.selected_app_id, Some(OTHER_APP_ID));
}

#[test]
fn set_games_keeps_a_valid_selection() {
    let mut session = session(Some(ANOTHER_APP_ID));
    session.set_games(vec![test_game(SILKSONG_APP_ID), test_game(ANOTHER_APP_ID)]);
    assert_eq!(session.settings.selected_app_id, Some(ANOTHER_APP_ID));
}

#[test]
fn set_games_clears_the_selection_without_games() {
    let mut session = session(Some(OTHER_APP_ID));
    session.set_games(Vec::new());
    assert_eq!(session.settings.selected_app_id, None);
    assert!(session.selected_game().is_none());
}

#[test]
fn set_games_bumps_the_mods_revision() {
    let mut session = session(None);
    session.set_games(vec![test_game(OTHER_APP_ID)]);
    assert_eq!(session.mods_revision, 1);
}

#[test]
fn selected_profile_belongs_to_the_selected_game() {
    let mut session = session(Some(OTHER_APP_ID));
    session.set_games(vec![test_game(OTHER_APP_ID)]);
    assert_eq!(
        session.selected_profile(),
        Some(GameProfileProps::bepinex(OTHER_APP_ID))
    );
}
