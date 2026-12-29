use bevy::prelude::*;

/// the screen that is open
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

/// what the game does on each frame (`Update`), in this order
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameSet {
    /// reads the messages of game-server. On every screen: the match starts before the map opens
    Receive,
    /// the player moves the camera, selects, gives orders. Only during a match
    Play,
    /// draws what has changed. Only during a match
    Show,
}

pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .configure_sets(Update, (FrameSet::Receive, FrameSet::Play, FrameSet::Show).chain())
            .configure_sets(
                Update,
                (FrameSet::Play, FrameSet::Show).run_if(in_state(AppState::InGame)),
            );
    }
}
