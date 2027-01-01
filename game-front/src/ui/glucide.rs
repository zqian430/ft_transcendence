use bevy::prelude::*;

use game_protocol::GameEvent;
use game_protocol::ServerMsg;

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;
use crate::ui::shared::{GREY, ui_text};

/// the player's glucide, as last sent by game-server
/// (the server calls this resource "carbs", the game calls it glucide)
#[derive(Resource, Default)]
struct Glucide {
    /// what the player can spend now
    stock: f32,
    /// the most they can hold, they gain nothing above it
    max: f32,
    /// glucide gained per second
    per_sec: f32,
}

/// marker on the text that shows the stock
#[derive(Component)]
struct GlucideStock;

/// what is written after the stock, smaller
#[derive(Component)]
enum GlucideDetail {
    Max,
    Production,
}

/// where the glucide HUD sits on screen
const GLUCIDE_TOP: Val = Val::Px(12.0);
const GLUCIDE_LEFT: Val = Val::Px(16.0);
const STOCK_FONT: f32 = 24.0;
/// small enough to stay away from the remaining time on a small screen
const DETAIL_FONT: f32 = 14.0;
/// the stock is full: what the player gains is lost
const FULL_COLOR: Color = Color::srgb(1.0, 0.6, 0.2);

/// keeps the local glucide stock and production up to date from server messages
fn receive_glucide(
    mut messages: MessageReader<FromServer>,
    mut glucide: ResMut<Glucide>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { carbs, max_carbs, carbs_per_sec, .. }) => {
                glucide.stock = *carbs;
                glucide.max = *max_carbs;
                glucide.per_sec = *carbs_per_sec;
            }
            ServerMsg::Game(GameEvent::CarbsChanged { carbs, max_carbs }) => {
                glucide.stock = *carbs;
                glucide.max = *max_carbs;
            }
            ServerMsg::Game(GameEvent::CarbsProduction { carbs_per_sec }) => {
                glucide.per_sec = *carbs_per_sec;
            }
            _ => {}
        }
    }
}

/// spawns the glucide HUD once the in-game screen exists
fn glucide_ui(mut commands: Commands) {
    let detail = |part: GlucideDetail| {
        (part, TextSpan::default(), TextFont::from_font_size(DETAIL_FONT), TextColor(GREY))
    };
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        GlucideStock,
        Node {
            position_type: PositionType::Absolute,
            top: GLUCIDE_TOP,
            left: GLUCIDE_LEFT,
            ..default()
        },
        ui_text("", STOCK_FONT, Color::WHITE),
        children![detail(GlucideDetail::Max), detail(GlucideDetail::Production)],
    ));
}

/// the values can arrive before the screen exists: compare them with the shown texts
fn update_glucide(
    glucide: Res<Glucide>,
    line: Single<(&mut Text, &mut TextColor), With<GlucideStock>>,
    mut details: Query<(&mut TextSpan, &GlucideDetail)>,
) {
    let (mut stock, mut color) = line.into_inner();
    stock.set_if_neq(Text(format!("Glucide: {:.1}", glucide.stock)));
    let is_full = glucide.stock >= glucide.max;
    color.set_if_neq(TextColor(if is_full { FULL_COLOR } else { Color::WHITE }));

    for (mut span, detail) in &mut details {
        let shown = match detail {
            GlucideDetail::Max => format!(" / {}", glucide.max),
            GlucideDetail::Production => format!("  +{:.1} / s", glucide.per_sec),
        };
        if span.0 != shown {
            span.0 = shown;
        }
    }
}

pub struct GlucidePlugin;

impl Plugin for GlucidePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Glucide>().add_systems(OnEnter(AppState::InGame), glucide_ui).add_systems(
            Update,
            (receive_glucide.in_set(FrameSet::Receive), update_glucide.in_set(FrameSet::Show)),
        );
    }
}
