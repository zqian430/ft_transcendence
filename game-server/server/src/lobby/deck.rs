use game_engine::{CardDatabase, constants::HAND_SIZE};
use game_protocol::DeckMsg;

use super::{Decks, Players, UserId};

pub fn handle(
    players: &Players,
    decks: &mut Decks,
    cards: &CardDatabase,
    from: UserId,
    cmd: DeckMsg,
) {
    match cmd {
        DeckMsg::AddCard { name } => add_card(players, decks, cards, from, name),
        DeckMsg::RemoveCard { name } => remove_card(players, decks, cards, from, name),
        DeckMsg::ReplaceCard { prev, new } => replace_card(players, decks, cards, from, prev, new),
        DeckMsg::ResetDeck => reset_deck(decks, from),
    }
}

fn add_card(
    players: &Players,
    decks: &mut Decks,
    cards: &CardDatabase,
    from: UserId,
    name: String,
) {
    let Some(msg_sender) = players.get(&from) else {
        return;
    };

    // Check card exist (private cards are unknown to the players)
    if cards.get_public_id_of(&name).is_none() {
        msg_sender.send_error(format!("unknown card {name}"));
        return;
    }

    // Init deck if needed
    let deck = decks.entry(from).or_default();
    if deck.len() == 2 * HAND_SIZE {
        msg_sender.send_error(format!("deck is already full"));
        return;
    }

    if deck.contains(&name) {
        msg_sender.send_error(format!("{name} already in deck"));
        return;
    }
    deck.push(name);
}

fn remove_card(
    players: &Players,
    decks: &mut Decks,
    cards: &CardDatabase,
    from: UserId,
    name: String,
) {
    let Some(msg_sender) = players.get(&from) else {
        return;
    };

    // Check card exist
    if cards.get_public_id_of(&name).is_none() {
        msg_sender.send_error(format!("unknown card {name}"));
        return;
    }

    // Init deck if needed
    let deck = decks.entry(from).or_default();
    if deck.len() == 0 {
        msg_sender.send_error(format!("deck is empty"));
        return;
    }

    if !deck.contains(&name) {
        msg_sender.send_error(format!("{name} not in deck"));
        return;
    }
    deck.retain(|card| card != &name);
}

fn replace_card(
    players: &Players,
    decks: &mut Decks,
    cards: &CardDatabase,
    from: UserId,
    prev: String,
    new: String,
) {
    let Some(msg_sender) = players.get(&from) else {
        return;
    };

    // Check cards exists
    if cards.get_public_id_of(&prev).is_none() {
        msg_sender.send_error(format!("unknown card {prev}"));
        return;
    }
    if cards.get_public_id_of(&new).is_none() {
        msg_sender.send_error(format!("unknown card {new}"));
        return;
    }

    // Init deck if needed
    let deck = decks.entry(from).or_default();
    if deck.len() == 0 {
        msg_sender.send_error(format!("deck is empty"));
        return;
    }

    if !deck.contains(&prev) {
        msg_sender.send_error(format!("{prev} is not in deck"));
        return;
    }
    if deck.contains(&new) {
        msg_sender.send_error(format!("{new} already in deck"));
        return;
    }

    deck.retain(|card| card != &prev);
    deck.push(new);
}

fn reset_deck(decks: &mut Decks, from: UserId) {
    decks.remove(&from);
}
