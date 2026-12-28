//! Tell the player when somebody is eliminated, and who: a short announcement
//! at the top of the map, which goes away by itself.

use bevy::prelude::*;
use game_protocol::{GameEvent, ServerMsg};

use crate::network::FromServer;
use crate::ui::in_game_screen::InGameUi;
use crate::units::deployed::OtherPlayers;

/// how many seconds an announcement stays on screen
const ANNOUNCEMENT_SECONDS: f32 = 5.0;
/// distance from the top of the screen: leaves room for the server errors above
const TOP: Val = Val::Px(150.0);

/// the column that holds the announcements: several players can be eliminated together
#[derive(Component)]
pub struct EliminationList;

/// on each announcement: how long it remains visible
#[derive(Component)]
pub struct EliminationTimer(Timer);

/// `InGameUi` removes the column, and what it still shows, at the end of the match
pub fn elimination_ui(mut commands: Commands) {
    commands.spawn((
        InGameUi,
        EliminationList,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            top: TOP,
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            ..default()
        },
    ));
}

/// game-server also sends BaseDestroyed when a base falls, always with PlayerEliminated:
/// only the second one is announced
pub fn announce_eliminations(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    players: Res<OtherPlayers>,
    list: Single<Entity, With<EliminationList>>,
) {
    for FromServer(message) in messages.read() {
        let ServerMsg::Game(GameEvent::PlayerEliminated { player }) = message else {
            continue;
        };
        // the server never sends the player their own name in the list of players
        let is_other = players.contains(player);
        let title = if is_other {
            format!("{player} is eliminated")
        } else {
            "You are eliminated".to_string()
        };
        commands.entity(*list).with_children(|list| {
            let mut panel = list.spawn((
                EliminationTimer(Timer::from_seconds(ANNOUNCEMENT_SECONDS, TimerMode::Once)),
                Pickable::IGNORE,
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
            ));
            panel.with_child(line(title, 20.0));
            if !is_other {
                panel.with_child(line("You can keep watching or leave the game".to_string(), 16.0));
            }
        });
    }
}

fn line(text: String, font_size: f32) -> impl Bundle {
    (
        Pickable::IGNORE,
        Text::new(text),
        TextFont::from_font_size(font_size),
        TextColor::WHITE,
    )
}

pub fn remove_old_announcements(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut EliminationTimer)>,
) {
    for (entity, mut timer) in &mut shown {
        if timer.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
