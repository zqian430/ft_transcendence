use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    MainMenu,
    Connection,
    Lobby,
    DeckBuilding,
    SearchGame,
    InGame,
    Stats,
}

