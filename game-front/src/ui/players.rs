//! the list of the other players, under the glucide: teammates, then opponents.
//! In 2v2v2, game-server does not say which opponents play together

use bevy::prelude::*;
use bevy::text::Strikethrough;
use game_protocol::{GameEvent, PlayerState, ServerMsg};

use crate::network::FromServer;
use crate::ui::in_game_screen::InGameUi;
use crate::units::models::Side;

/// the other players, as last sent by game-server
#[derive(Resource, Default)]
pub struct Players {
    teammates: Vec<PlayerState>,
    opponents: Vec<PlayerState>,
}

impl Players {
    fn find(&mut self, name: &str) -> Option<&mut PlayerState> {
        self.teammates.iter_mut().chain(&mut self.opponents).find(|player| player.name == name)
    }
}

/// marker on the panel that contains the list
#[derive(Component)]
pub struct PlayersPanel;

/// where the panel sits on screen
const PLAYERS_TOP: Val = Val::Px(52.0);
const PLAYERS_LEFT: Val = Val::Px(16.0);
const TITLE_FONT: f32 = 20.0;
const NAME_FONT: f32 = 16.0;
/// side of the coloured square before each name
const SQUARE: Val = Val::Px(10.0);
/// colour of the elements, and of the players who are eliminated
const GREY: Color = Color::srgb(0.75, 0.75, 0.75);

/// keeps the list the same as what the server says
pub fn receive_players(mut messages: MessageReader<FromServer>, mut players: ResMut<Players>) {
    for FromServer(message) in messages.read() {
        match message {
            // at the start, and after a reload of the page
            ServerMsg::Game(GameEvent::Snapshot { teammates, opponents, .. }) => {
                players.teammates = teammates.clone();
                players.opponents = opponents.clone();
            }
            // both are also sent for the player, who is not in the list
            ServerMsg::Game(GameEvent::ElementChosen { player, element }) => {
                if let Some(player) = players.find(player) {
                    player.element = Some(*element);
                }
            }
            ServerMsg::Game(GameEvent::PlayerEliminated { player }) => {
                if let Some(player) = players.find(player) {
                    player.eliminated = true;
                }
            }
            _ => {}
        }
    }
}

/// spawns the empty panel, filled by `update_players`
pub fn players_ui(mut commands: Commands) {
    commands.spawn((
        InGameUi,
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
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
    ));
}

/// writes the list again when it changes, or when the panel has just been spawned
pub fn update_players(
    mut commands: Commands,
    players: Res<Players>,
    panel: Single<(Entity, Ref<PlayersPanel>)>,
) {
    let (entity, marker) = &*panel;
    if !players.is_changed() && !marker.is_added() {
        return;
    }
    commands.entity(*entity).despawn_children().with_children(|list| {
        spawn_team(list, "Your team", &players.teammates, Side::Teammate);
        spawn_team(list, "Opponents", &players.opponents, Side::Opponent);
    });
}

/// a title, then one line per player
fn spawn_team(list: &mut ChildSpawnerCommands, title: &str, team: &[PlayerState], side: Side) {
    // nobody has a teammate in a free-for-all
    if team.is_empty() {
        return;
    }
    list.spawn((
        label(title, TITLE_FONT, Color::WHITE),
        Node { margin: UiRect::top(Val::Px(6.0)), ..default() },
    ));
    for player in team {
        spawn_player(list, player, side);
    }
}

/// a square in the colour of the player's units on the map, their name, then their element
fn spawn_player(list: &mut ChildSpawnerCommands, player: &PlayerState, side: Side) {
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
        let mut name = line.spawn(label(&player.name, NAME_FONT, text));
        if player.eliminated {
            name.insert(Strikethrough);
        }
        if let Some(element) = player.element {
            // pushed to the right: the elements are aligned under each other
            line.spawn((
                Pickable::IGNORE,
                Node { margin: UiRect::left(Val::Auto), ..default() },
            ))
            .with_child(label(&format!("{element:?}"), NAME_FONT, GREY));
        }
    });
}

fn label(text: &str, size: f32, color: Color) -> impl Bundle + use<> {
    (Pickable::IGNORE, Text::new(text), TextFont::from_font_size(size), TextColor(color))
}
