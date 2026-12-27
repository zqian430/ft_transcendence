use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use game_protocol::{ClientMsg, DeckMsg, MatchmakingMsg, TeamMode};

use crate::network::ToServer;
use crate::ui::screen::{centered_column, spawn_button};

#[derive(Component)]
pub struct LobbyUi;

#[derive(Component)]
pub struct PlayButton;

/// a kind of game: each one has its own queue in game-server
struct Format {
    label: &'static str,
    team_mode: TeamMode,
    nb_teams: u8,
}

const fn format(label: &'static str, team_mode: TeamMode, nb_teams: u8) -> Format {
    Format { label, team_mode, nb_teams }
}

/// every game game-server accepts: up to six players, alone or in teams of two
const FORMATS: [Format; 7] = [
    format("2", TeamMode::Solo, 2),
    format("3", TeamMode::Solo, 3),
    format("4", TeamMode::Solo, 4),
    format("5", TeamMode::Solo, 5),
    format("6", TeamMode::Solo, 6),
    format("2v2", TeamMode::Duo, 2),
    format("2v2v2", TeamMode::Duo, 3),
];

/// the lines of the screen: a title and its team mode
const MODES: [(&str, TeamMode); 2] = [
    ("Free for all: number of players", TeamMode::Solo),
    ("Teams of two", TeamMode::Duo),
];

/// the format the player has chosen: its index in FORMATS, kept from one game to the next
#[derive(Resource, Default)]
pub struct ChosenFormat(usize);

/// the button of a format: its index in FORMATS
#[derive(Component)]
pub struct FormatButton(usize);

const FORMAT_COLOR: Color = Color::srgb(0.2, 0.22, 0.28);
const CHOSEN_COLOR: Color = Color::srgb(0.2, 0.45, 0.95);

/// game-server refuses the queue without a deck of 8 cards: everybody plays this one
/// until the deck building screen exists (#121)
const DEFAULT_DECK: [&str; 8] = [
    "Archer", "Bombo", "Cochonlier", "Tower", "Wall", "Fireball", "Freeze", "Heal",
];

pub fn lobby_ui(mut commands: Commands) {
    commands
        .spawn((
            LobbyUi,
            centered_column(),
        ))
        .with_children(|screen| {
            for (title, team_mode) in MODES {
                screen.spawn((
                    Text::new(title),
                    TextFont::from_font_size(20.0),
                    TextColor::WHITE,
                ));
                screen
                    .spawn(Node {
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for (index, format) in FORMATS.iter().enumerate() {
                            if format.team_mode == team_mode {
                                spawn_format(row, index, format.label);
                            }
                        }
                    });
            }
            spawn_button(screen, PlayButton, "Play");
        });
}

fn spawn_format(row: &mut ChildSpawnerCommands, index: usize, label: &str) {
    row.spawn((
        FormatButton(index),
        Button,
        Hovered::default(),
        Node {
            padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
            ..default()
        },
        BackgroundColor(FORMAT_COLOR),
    ))
    .with_children(|button| {
        button.spawn((
            Pickable::IGNORE,
            Text::new(label),
            TextFont::from_font_size(20.0),
            TextColor::WHITE,
        ));
    });
}

/// the player clicked on a format
pub fn choose_format(
    event: On<Activate>,
    buttons: Query<&FormatButton>,
    mut chosen: ResMut<ChosenFormat>,
) {
    if let Ok(FormatButton(index)) = buttons.get(event.entity) {
        chosen.0 = *index;
    }
}

/// the chosen format has another colour
pub fn show_chosen_format(
    chosen: Res<ChosenFormat>,
    mut buttons: Query<(&FormatButton, &mut BackgroundColor)>,
) {
    for (FormatButton(index), mut color) in &mut buttons {
        let wanted = if *index == chosen.0 { CHOSEN_COLOR } else { FORMAT_COLOR };
        color.set_if_neq(BackgroundColor(wanted));
    }
}

/// the player clicked on "Play": sends the deck, then joins the queue of the chosen format
pub fn join_queue(
    event: On<Activate>,
    buttons: Query<(), With<PlayButton>>,
    chosen: Res<ChosenFormat>,
    mut orders: MessageWriter<ToServer>,
) {
    // Activate is sent for every button of the game: the cards of the hand too
    if !buttons.contains(event.entity) {
        return;
    }
    // game-server keeps the deck of the previous game: adding the same cards would be an error
    orders.write(ToServer(ClientMsg::Deck(DeckMsg::ResetDeck)));
    for card in DEFAULT_DECK {
        orders.write(ToServer(ClientMsg::Deck(DeckMsg::AddCard { name: card.to_string() })));
    }
    let format = &FORMATS[chosen.0];
    orders.write(ToServer(ClientMsg::Matchmaking(MatchmakingMsg::JoinQueue {
        team_mode: format.team_mode,
        nb_teams: format.nb_teams,
    })));
}

pub fn despawn_lobby_ui(mut commands: Commands, query: Query<Entity, With<LobbyUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
