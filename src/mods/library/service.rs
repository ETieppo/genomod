use crate::core::app_error::AppErrorEnum;
use crate::core::game_props::GameProps;
use std::collections::BTreeMap;

pub fn discover_games() -> Result<Vec<GameProps>, AppErrorEnum> {
    let steam_dir = steamlocate::SteamDir::locate()?;
    let mut games_by_id = BTreeMap::new();
    for library in steam_dir.libraries()?.filter_map(Result::ok) {
        for app in library.apps().filter_map(Result::ok) {
            let install_dir = library.resolve_app_dir(&app);
            let Some(name) = app.name.clone() else {
                continue;
            };
            if !install_dir.is_dir() {
                continue;
            }
            games_by_id.entry(app.app_id).or_insert(GameProps {
                app_id: app.app_id,
                name,
                install_dir,
            });
        }
    }
    let mut games = games_by_id.into_values().collect::<Vec<_>>();
    games.sort_by_key(|game| game.name.to_lowercase());
    Ok(games)
}
