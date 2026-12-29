//! tells the web page around the game when a match starts and ends:
//! the friends panel of the platform is hidden during a match

use bevy::prelude::*;
use wasm_bindgen::prelude::*;

use crate::game_state::AppState;

#[wasm_bindgen]
extern "C" {
    // defined by the platform (web-front/src/auth/LoginPopup.tsx)
    #[wasm_bindgen(js_namespace = window, js_name = setInGame, catch)]
    fn js_set_in_game(in_game: bool) -> Result<(), JsValue>;
}

fn match_started() {
    set_in_game(true);
}

fn match_ended() {
    set_in_game(false);
}

fn set_in_game(in_game: bool) {
    // "make bin": there is no web page around the game
    if !cfg!(target_arch = "wasm32") {
        return;
    }
    if js_set_in_game(in_game).is_err() {
        warn!("the friends panel is not on this page");
    }
}

pub struct PagePlugin;

impl Plugin for PagePlugin {
    fn build(&self, app: &mut App) {
        // the page hides the friends panel during a match
        app.add_systems(OnEnter(AppState::InGame), match_started)
            .add_systems(OnExit(AppState::InGame), match_ended);
    }
}
