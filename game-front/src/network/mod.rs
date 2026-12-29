//! the connection to game-server: one WebSocket, JSON messages (game-server/protocol)

mod login;
mod reconnection;
mod socket;

use std::sync::mpsc::{Receiver, Sender, channel};

use bevy::prelude::*;
use game_protocol::{ClientMsg, ServerMsg};
use web_sys::WebSocket;

use crate::game_state::AppState;
use reconnection::{Next, Reconnection};

/// game-server closes with this code when the account is already connected
const ALREADY_CONNECTED: u16 = 4001;

const CANNOT_REACH: &str = "Cannot reach the game server. Press a key to try again.";
const RECONNECTING: &str = "Connection lost. Reconnecting...";
const OTHER_TAB: &str =
    "This account is already playing in another tab. Close it, then reload this page.";

/// a message from game-server
#[derive(Message)]
pub struct FromServer(pub ServerMsg);

/// a command for game-server: any system can write one
#[derive(Message)]
pub struct ToServer(pub ClientMsg);

/// what the player reads on the screen, empty when all is well
#[derive(Resource, Default)]
pub struct ConnectionStatus(pub &'static str);

/// what the browser tells the game
pub enum NetEvent {
    LoggedIn,
    LoggedOut,
    Token(String),
    Opened,
    Text(String),
    Closed(u16),
    Failed,
}

/// the browser calls us back between two frames: it leaves its events in a channel, read_network takes them
pub struct Network {
    sender: Sender<NetEvent>,
    receiver: Receiver<NetEvent>,
    socket: Option<WebSocket>,
    connecting: bool,
    reconnection: Reconnection,
    // the player has just logged in: the game does not have the keyboard back yet
    needs_focus: bool,
}

impl Default for Network {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self {
            sender,
            receiver,
            socket: None,
            connecting: false,
            reconnection: Reconnection::default(),
            needs_focus: false,
        }
    }
}

impl Network {
    pub fn connect(&mut self) {
        self.connecting = true;
        login::request_token(self.sender.clone());
    }

    pub fn is_connecting(&self) -> bool {
        self.connecting
    }

    pub fn is_connected(&self) -> bool {
        self.socket.is_some()
    }

    /// the connection closed or could not open: returns what the player reads.
    /// `first`: the game was not connected before, the player tries again with a key
    fn connection_failed(&mut self, close_code: Option<u16>, first: bool) -> &'static str {
        self.socket = None;
        self.connecting = false;
        if first && close_code != Some(ALREADY_CONNECTED) {
            CANNOT_REACH
        } else if self.reconnection.retry(close_code) {
            RECONNECTING
        } else {
            OTHER_TAB
        }
    }
}

fn start_connection(mut network: NonSendMut<Network>, mut status: ResMut<ConnectionStatus>) {
    status.0 = "Connecting...";
    network.connect();
}

pub struct NetworkPlugin;

impl Plugin for NetworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_non_send::<Network>()
            .init_resource::<ConnectionStatus>()
            .add_message::<FromServer>()
            .add_message::<ToServer>()
            .add_systems(Startup, wait_for_login)
            .add_systems(OnEnter(AppState::Connection), start_connection)
            .add_systems(PreUpdate, (read_network, reconnect, log_messages).chain())
            .add_systems(PostUpdate, send_messages);
    }
}

fn wait_for_login(network: NonSend<Network>) {
    login::listen_login(network.sender.clone());
}

fn read_network(
    mut network: NonSendMut<Network>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut status: ResMut<ConnectionStatus>,
    mut from_server: MessageWriter<FromServer>,
) {
    if network.needs_focus {
        network.needs_focus = !login::focus_game();
    }
    let in_connection = *state.get() == AppState::Connection;
    while let Ok(event) = network.receiver.try_recv() {
        match event {
            NetEvent::LoggedIn => {
                network.needs_focus = true;
                // in the intro, the next screen connects
                let started = *state.get() != AppState::Intro;
                if started && !network.connecting && !network.is_connected() {
                    status.0 = "Connecting...";
                    network.connect();
                }
            }
            NetEvent::LoggedOut => {
                network.connecting = false;
                network.reconnection.stop();
                status.0 = "Log in to play";
                login::open_login();
            }
            NetEvent::Token(token) => match socket::open_socket(&token, network.sender.clone()) {
                Ok(socket) => network.socket = Some(socket),
                Err(e) => {
                    warn!("cannot open the WebSocket: {e:?}");
                    status.0 = network.connection_failed(None, in_connection);
                }
            },
            NetEvent::Opened => {
                network.connecting = false;
                if in_connection {
                    status.0 = "";
                    next.set(AppState::Lobby);
                } else {
                    // the match stays on the screen: game-server sends it again, or refuses the player
                    network.reconnection.opened();
                }
            }
            NetEvent::Text(text) => match serde_json::from_str::<ServerMsg>(&text) {
                Ok(msg) => {
                    if network.reconnection.is_active() && matches!(msg, ServerMsg::Game(_)) {
                        network.reconnection.stop();
                        status.0 = "";
                    }
                    from_server.write(FromServer(msg));
                }
                Err(e) => warn!("unknown message from game-server: {e}"),
            },
            NetEvent::Closed(code) => {
                status.0 = network.connection_failed(Some(code), in_connection);
            }
            NetEvent::Failed => {
                status.0 = network.connection_failed(None, in_connection);
            }
        }
    }
}

/// after a lost connection: tries again, then opens the lobby if the match is over
fn reconnect(
    time: Res<Time<Real>>,
    mut network: NonSendMut<Network>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut status: ResMut<ConnectionStatus>,
) {
    match network.reconnection.tick(time.delta()) {
        Some(Next::Connect) => network.connect(),
        Some(Next::NoMatch) => {
            status.0 = "";
            // the result of a match stays open until the player closes it
            if *state.get() != AppState::Stats {
                next.set_if_different(AppState::Lobby);
            }
        }
        None => {}
    }
}

fn log_messages(mut messages: MessageReader<FromServer>) {
    for message in messages.read() {
        debug!("from game-server: {:?}", message.0);
    }
}

fn send_messages(network: NonSend<Network>, mut messages: MessageReader<ToServer>) {
    for ToServer(command) in messages.read() {
        let open = |socket: &&WebSocket| socket.ready_state() == WebSocket::OPEN;
        let Some(socket) = network.socket.as_ref().filter(open) else {
            warn!("not connected, command not sent: {command:?}");
            continue;
        };
        match serde_json::to_string(command) {
            Ok(json) => {
                if let Err(e) = socket.send_with_str(&json) {
                    warn!("command not sent: {e:?}");
                }
            }
            Err(e) => warn!("command not sent: {e}"),
        }
    }
}
