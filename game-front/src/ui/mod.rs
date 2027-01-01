mod announcements;
pub mod card_upgrades;
pub mod chat;
mod connection_screen;
mod effects;
pub mod element_screen;
mod glucide;
pub mod hand;
mod intro_screen;
mod leave_button;
mod lobby_screen;
pub mod minimap;
mod play_card;
mod players;
mod remaining_time;
mod result_screen;
mod search_screen;
mod server_errors;
pub mod shared;
pub mod shop;
mod special_events;
pub mod spectator;

use bevy::prelude::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        // the screens outside the match
        app.add_plugins((
            intro_screen::IntroScreenPlugin,
            connection_screen::ConnectionScreenPlugin,
            lobby_screen::LobbyScreenPlugin,
            search_screen::SearchScreenPlugin,
            element_screen::ElementScreenPlugin,
            result_screen::ResultScreenPlugin,
            server_errors::ServerErrorsPlugin,
        ));
        // what is in front of the map
        app.add_plugins((
            announcements::AnnouncementsPlugin,
            card_upgrades::CardUpgradesPlugin,
            chat::ChatPlugin,
            effects::EffectsPlugin,
            glucide::GlucidePlugin,
            hand::HandPlugin,
            leave_button::LeaveButtonPlugin,
            minimap::MinimapPlugin,
            play_card::PlayCardPlugin,
            players::PlayersListPlugin,
            remaining_time::RemainingTimePlugin,
            shop::ShopPlugin,
            special_events::SpecialEventsPlugin,
            spectator::SpectatorPlugin,
        ));
    }
}
