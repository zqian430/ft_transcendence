use game_protocol::{ChatEvent, ChatMsg, ServerMsg};

use crate::constants::CHAT_MAX_LEN;

use super::{InGame, Players, UserId};

/// name the others see: the one of his game if he plays, even if he changed it since
fn shown_name<'a>(in_game: &'a InGame, user: &'a UserId) -> &'a str {
    in_game
        .get_key_value(user)
        .map_or(&user.name, |(player, _)| &player.name)
}

pub fn handle(players: &Players, in_game: &InGame, from: UserId, msg: ChatMsg) {
    match msg {
        ChatMsg::Global { text } => chat_global(players, in_game, from, text),
        ChatMsg::Private { to, text } => chat_private(players, in_game, from, to, text),
    }
}

fn chat_global(players: &Players, in_game: &InGame, from: UserId, text: String) {
    if let Some(err_mes) = check_valid_chat_message(&text) {
        if let Some(msg_sender_from_player) = players.get(&from) {
            msg_sender_from_player.send_error(err_mes);
        }
        return;
    }
    for (player, msg_sender) in players.iter() {
        if *player != from {
            msg_sender.send_lossy(ServerMsg::Chat(ChatEvent::Global {
                from: shown_name(in_game, &from).to_string(),
                text: text.clone(),
            }));
        }
    }
}

fn chat_private(players: &Players, in_game: &InGame, from: UserId, to: String, text: String) {
    if let Some(err_mes) = check_valid_chat_message(&text) {
        if let Some(msg_sender_from_player) = players.get(&from) {
            msg_sender_from_player.send_error(err_mes);
        }
        return;
    }

    // several players can have this name: the one in the same game first
    let game = in_game.get(&from);
    let to_player = players
        .iter()
        .filter(|(player, _)| shown_name(in_game, player) == to)
        .max_by_key(|(player, _)| game.is_some() && in_game.get(player) == game);
    if let Some((_, msg_sender_to_player)) = to_player {
        msg_sender_to_player.send_lossy(ServerMsg::Chat(ChatEvent::Private {
            from: shown_name(in_game, &from).to_string(),
            text,
        }));
    } else if let Some(msg_sender_from_player) = players.get(&from) {
        msg_sender_from_player.send_error(format!("user {to} is not connected"));
    }
}

fn check_valid_chat_message(text: &str) -> Option<&str> {
    if text.chars().count() > CHAT_MAX_LEN {
        return Some("message exceeds max length");
    }
    None
}
