//! Tell the player when somebody is eliminated, what happens to their alliances and to their cards:
//! a short announcement at the top of the map, which goes away by itself.

use bevy::prelude::*;
use game_protocol::AllianceCancelReason::NoOpponentLeft;
use game_protocol::{GameEvent, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;
use crate::players::{OtherPlayers, receive_players};
use crate::ui::shared::{notice, ui_text};

/// how many seconds an announcement stays on screen
const ANNOUNCEMENT_SECONDS: f32 = 5.0;
/// why game-server cancels an alliance or a request
const KEEP_AN_ENEMY: &str = "Every player must keep an enemy";
/// distance from the top of the screen: leaves room for the server errors above
const TOP: Val = Val::Px(150.0);

/// the column that holds the announcements: several things can happen together
#[derive(Component)]
struct AnnouncementList;

/// on each announcement: how long it remains visible
#[derive(Component)]
struct AnnouncementTimer(Timer);

/// `DespawnOnExit` removes the column, and what it still shows, at the end of the match
fn announcements_ui(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        AnnouncementList,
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

fn announce(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    players: Res<OtherPlayers>,
    list: Single<Entity, With<AnnouncementList>>,
) {
    for FromServer(message) in messages.read() {
        let ServerMsg::Game(event) = message else {
            continue;
        };
        let Some((title, details)) = announcement(event, &players) else {
            continue;
        };
        commands.entity(*list).with_children(|list| {
            let timer = Timer::from_seconds(ANNOUNCEMENT_SECONDS, TimerMode::Once);
            let mut panel = list.spawn((AnnouncementTimer(timer), notice()));
            panel.with_child(ui_text(title, 20.0, Color::WHITE));
            if !details.is_empty() {
                panel.with_child(ui_text(details, 16.0, Color::WHITE));
            }
        });
    }
}

/// a title and a second line, which can be empty. None: nothing to announce
fn announcement(event: &GameEvent, players: &OtherPlayers) -> Option<(String, &'static str)> {
    Some(match event {
        // game-server also sends BaseDestroyed when a base falls, always with PlayerEliminated:
        // only the second one is announced
        GameEvent::PlayerEliminated { player } if players.contains(player) => {
            (format!("{player} is eliminated"), "")
        }
        // the server never sends the player their own name in the list of players
        GameEvent::PlayerEliminated { .. } => (
            "You are eliminated".to_string(),
            "You can keep watching or leave the game",
        ),
        GameEvent::AllianceRequest { from } => {
            (format!("{from} wants an alliance with you"), "Answer in the list of players")
        }
        GameEvent::AllianceAccepted { with } => (format!("{with} is now your ally"), ""),
        GameEvent::AllianceRejected { with } => (format!("{with} refused the alliance"), ""),
        GameEvent::AllianceBroke { from } => (format!("{from} broke the alliance"), ""),
        // the other reason is an elimination, already announced
        GameEvent::AllianceCancelled { with, reason: NoOpponentLeft, .. } => {
            (format!("Your alliance with {with} is over"), KEEP_AN_ENEMY)
        }
        GameEvent::InvitationCancelled { reason: NoOpponentLeft, .. } => {
            ("An alliance request is cancelled".to_string(), KEEP_AN_ENEMY)
        }
        GameEvent::CardUpgraded { card, level, .. } => (format!("{card} is now level {level}"), ""),
        GameEvent::PassiveUpgradeFinished { node } => (format!("{node} is now active"), ""),
        _ => return None,
    })
}

fn remove_old_announcements(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut AnnouncementTimer)>,
) {
    for (entity, mut timer) in &mut shown {
        if timer.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub struct AnnouncementsPlugin;

impl Plugin for AnnouncementsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), announcements_ui).add_systems(
            Update,
            (
                announce.in_set(FrameSet::Receive).after(receive_players),
                remove_old_announcements.in_set(FrameSet::Show),
            ),
        );
    }
}
