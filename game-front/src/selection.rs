use bevy::prelude::*;
use game_protocol::EntityId;

/// what the next click on the map is for
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub enum Selection {
    #[default]
    Nothing,
    /// play this card
    Card(String),
    /// send these units, never empty
    Units(Vec<EntityId>),
}
