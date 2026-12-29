use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Intro,
    Connection,
    Lobby,
    SearchGame,
    ChooseElement,
    InGame,
    Stats,
}

