//! the list of the other players, under the glucide: teammates, then opponents.
//! In a free-for-all, the buttons of the alliances are next to the opponents

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::Strikethrough;
use bevy::ui_widgets::{Activate, Button};
use game_protocol::{ClientMsg, GameMsg, PlayerState};

use crate::game_state::{AppState, FrameSet};
use crate::network::ToServer;
use crate::players::{Alliance, OtherPlayers};
use crate::ui::leave_button::LeaveStep;
use crate::ui::shared::{GREY, PANEL_COLOR, PANEL_RADIUS, ui_text};
use crate::ui::spectator::is_spectator;
use crate::units::models::Side;

/// marker on the panel that contains the list
#[derive(Component)]
struct PlayersPanel;

/// a button of an alliance: the order it sends
#[derive(Component)]
struct AllianceButton(GameMsg);

/// where the panel sits on screen
const PLAYERS_TOP: Val = Val::Px(52.0);
const PLAYERS_LEFT: Val = Val::Px(16.0);
const TITLE_FONT: f32 = 20.0;
const NAME_FONT: f32 = 16.0;
/// side of the coloured square before each name
const SQUARE: Val = Val::Px(10.0);
const BUTTON_COLOR: Color = Color::srgb(0.25, 0.28, 0.36);

/// spawns the empty panel, filled by `update_players`
fn players_ui(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        PlayersPanel,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            top: PLAYERS_TOP,
            left: PLAYERS_LEFT,
            // 8 px above the first title, with its margin
            padding: UiRect::new(Val::Px(12.0), Val::Px(12.0), Val::Px(2.0), Val::Px(8.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            border_radius: BorderRadius::all(PANEL_RADIUS),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
    ));
}

/// writes the list again when it changes, or when the panel has just been spawned
fn update_players(
    mut commands: Commands,
    players: Res<OtherPlayers>,
    step: Res<LeaveStep>,
    panel: Single<(Entity, Ref<PlayersPanel>)>,
) {
    let (entity, marker) = &*panel;
    if !players.is_changed() && !marker.is_added() {
        return;
    }
    // an eliminated player has no alliance. Their elimination also changes `players`
    let alliances = (!is_spectator(step)).then_some(&*players);
    commands.entity(*entity).despawn_children().with_children(|list| {
        spawn_team(list, "Your team", &players.teammates, Side::Teammate, None);
        spawn_team(list, "Opponents", &players.opponents, Side::Opponent, alliances);
    });
}

/// a title, then one line per player, with the buttons of the `alliances` if there are any
fn spawn_team(
    list: &mut ChildSpawnerCommands,
    title: &str,
    team: &[PlayerState],
    side: Side,
    alliances: Option<&OtherPlayers>,
) {
    // nobody has a teammate in a free-for-all
    if team.is_empty() {
        return;
    }
    list.spawn((
        ui_text(title, TITLE_FONT, Color::WHITE),
        Node { margin: UiRect::top(Val::Px(6.0)), ..default() },
    ));
    for player in team {
        spawn_player(list, player, side, alliances);
    }
}

/// a square in the colour of the player's units on the map, their name, then their element
fn spawn_player(
    list: &mut ChildSpawnerCommands,
    player: &PlayerState,
    side: Side,
    alliances: Option<&OtherPlayers>,
) {
    let (square, text) = if player.eliminated {
        (GREY, GREY)
    } else {
        (side.color(), Color::WHITE)
    };
    list.spawn((
        Pickable::IGNORE,
        Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() },
    ))
    .with_children(|line| {
        line.spawn((
            Pickable::IGNORE,
            Node { width: SQUARE, height: SQUARE, ..default() },
            BackgroundColor(square),
        ));
        let mut name = line.spawn(ui_text(&player.name, NAME_FONT, text));
        if player.eliminated {
            name.insert(Strikethrough);
        }
        if let Some(element) = player.element {
            // pushed to the right: the elements are aligned under each other
            line.spawn((
                Pickable::IGNORE,
                Node { margin: UiRect::left(Val::Auto), ..default() },
            ))
            .with_child(ui_text(format!("{element:?}"), NAME_FONT, GREY));
        }
        if let Some(players) = alliances
            && !player.eliminated
        {
            spawn_alliance(line, &player.name, players);
        }
    });
}

/// where the alliance with this player is, and what the player can do
fn spawn_alliance(line: &mut ChildSpawnerCommands, name: &str, players: &OtherPlayers) {
    let name = name.to_string();
    match players.alliance_with(&name) {
        Alliance::None if players.can_ask(&name) => {
            spawn_order(line, "Ask alliance", GameMsg::RequestAlliance { to_player: name });
        }
        Alliance::None => {}
        Alliance::Asked => {
            line.spawn(ui_text("Alliance asked", NAME_FONT, GREY));
        }
        Alliance::Invited => {
            spawn_order(line, "Accept", GameMsg::AcceptAlliance { from_player: name.clone() });
            spawn_order(line, "Refuse", GameMsg::RejectAlliance { from_player: name });
        }
        Alliance::Allied => {
            line.spawn(ui_text("Ally", NAME_FONT, Side::Teammate.color()));
            spawn_order(line, "Break", GameMsg::BreakAlliance { with_player: name });
        }
    }
}

fn spawn_order(line: &mut ChildSpawnerCommands, label: &str, order: GameMsg) {
    line.spawn((
        AllianceButton(order),
        Button,
        Hovered::default(),
        Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)), ..default() },
        BackgroundColor(BUTTON_COLOR),
    ))
    .with_child(ui_text(label, NAME_FONT, Color::WHITE));
}

fn send_alliance_order(
    event: On<Activate>,
    buttons: Query<&AllianceButton>,
    mut players: ResMut<OtherPlayers>,
    mut orders: MessageWriter<ToServer>,
) {
    if let Ok(AllianceButton(order)) = buttons.get(event.entity) {
        players.apply_order(order);
        orders.write(ToServer(ClientMsg::Game(order.clone())));
    }
}

pub struct PlayersListPlugin;

impl Plugin for PlayersListPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), players_ui)
            .add_systems(Update, update_players.in_set(FrameSet::Show))
            .add_observer(send_alliance_order);
    }
}
