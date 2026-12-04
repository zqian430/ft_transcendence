
use serde::{Serialize};

#[derive(Serialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum ChatEvent {
    Global { from: String, text: String },
    Private { from: String, text: String },
}


#[derive(Serialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum MatchmakingEvent {
    Joined {},
    Left {},
    MatchFound {
        teammates: Vec<String>,
        opponents: Vec<String>,
    },
}
