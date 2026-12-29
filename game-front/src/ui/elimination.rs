//! Tell the player when somebody is eliminated, and who: a short announcement
//! at the top of the map, which goes away by itself.

use bevy::prelude::*;
use game_protocol::{GameEvent, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;
use crate::players::{OtherPlayers, receive_players};
use crate::ui::shared::{notice, ui_text};

/// how many seconds an announcement stays on screen
const ANNOUNCEMENT_SECONDS: f32 = 5.0;
/// distance from the top of the screen: leaves room for the server errors above
const TOP: Val = Val::Px(150.0);

/// the column that holds the announcements: several players can be eliminated together
#[derive(Component)]
struct EliminationList;

/// on each announcement: how long it remains visible
#[derive(Component)]
struct EliminationTimer(Timer);

/// `DespawnOnExit` removes the column, and what it still shows, at the end of the match
fn elimination_ui(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::InGame),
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
fn announce_eliminations(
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
            let timer = Timer::from_seconds(ANNOUNCEMENT_SECONDS, TimerMode::Once);
            let mut panel = list.spawn((EliminationTimer(timer), notice()));
            panel.with_child(ui_text(title, 20.0, Color::WHITE));
            if !is_other {
                panel.with_child(ui_text("You can keep watching or leave the game", 16.0, Color::WHITE));
            }
        });
    }
}

fn remove_old_announcements(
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

pub struct EliminationPlugin;

impl Plugin for EliminationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), elimination_ui).add_systems(
            Update,
            (
                announce_eliminations.in_set(FrameSet::Receive).after(receive_players),
                remove_old_announcements.in_set(FrameSet::Show),
            ),
        );
    }
}
