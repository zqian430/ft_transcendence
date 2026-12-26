use bevy::prelude::*;

use game_protocol::GameEvent;
use game_protocol::ServerMsg;

use crate::network::FromServer;
use crate::ui::in_game_screen::InGameUi;

/// how fast the player's glucide is produced: glucide gained per second.
/// (the server calls this resource "carbs", the game calls it glucide)
#[derive(Resource, Default)]
pub struct GlucideProduction(f32);

/// marker on the text node that shows the glucide production rate
#[derive(Component)]
pub struct ProductionText;

/// where the production HUD sits on screen
const PRODUCTION_TOP: Val = Val::Px(12.0);
const PRODUCTION_LEFT: Val = Val::Px(16.0);
const PRODUCTION_FONT: f32 = 24.0;

/// keeps the local glucide production rate up to date from server messages
pub fn receive_production(
    mut messages: MessageReader<FromServer>,
    mut production: ResMut<GlucideProduction>,
) {
    for FromServer(message) in messages.read() {
        if let ServerMsg::Game(
            GameEvent::Snapshot { carbs_per_sec, .. } | GameEvent::CarbsProduction { carbs_per_sec },
        ) = message
        {
            production.0 = *carbs_per_sec;
        }
    }
}

/// spawns the glucide production HUD once the in-game screen exists
pub fn production_ui(mut commands: Commands) {
    commands.spawn((
        InGameUi,
        ProductionText,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            top: PRODUCTION_TOP,
            left: PRODUCTION_LEFT,
            ..default()
        },
        Text::new(""),
        TextFont::from_font_size(PRODUCTION_FONT),
        TextColor(Color::WHITE),
    ));
}

/// the value can arrive before the screen exists: compare it with the shown text
pub fn update_production(
    production: Res<GlucideProduction>,
    mut text: Query<&mut Text, With<ProductionText>>,
) {
    let shown = format!("Glucide: +{:.1} / s", production.0);
    if let Ok(mut text) = text.single_mut()
        && text.0 != shown
    {
        text.0 = shown;
    }
}
