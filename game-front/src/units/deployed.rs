//! Units and buildings deployed on the map, kept in sync with game-server.

use std::collections::HashMap;

use bevy::prelude::*;

use game_protocol::{EntityId, EntityState, GameEvent, ServerMsg};

use crate::game_state::FrameSet;
use crate::network::FromServer;
use crate::players::{OtherPlayers, receive_players};
use crate::units::buffs::Buffs;
use crate::units::models::{spawn_model, BUILDINGS, Side, UnitModels};

/// a unit or building drawn on the map: one entry per server id
#[derive(Component)]
pub struct Deployed {
    pub id: EntityId,
    pub owner: Option<String>,
    pub side: Side,
    pub is_unit: bool,
    pub health: u32,
    pub max_health: u32,
    pub position: Vec2,
}

impl Deployed {
    fn update(&mut self, position: Vec2, health: u32, max_health: u32) {
        self.position = position;
        self.health = health;
        self.max_health = max_health;
    }

    pub fn is_ally(&self, players: &OtherPlayers) -> bool {
        players.is_ally(self.side, self.owner.as_ref())
    }
}

/// every deployed unit/building the player currently knows about
#[derive(Resource, Default)]
pub struct Units {
    pub entities: HashMap<EntityId, Entity>,
    /// the server does not send the maximum: highest health seen per id
    max_health: HashMap<EntityId, u32>,
}

impl Units {
    fn highest_health(&mut self, id: EntityId, health: u32) -> u32 {
        let highest = self.max_health.entry(id).or_default();
        *highest = health.max(*highest);
        *highest
    }
}

/// adds one entity from game-server: replaces the old one if it already exists
fn add_entity(
    commands: &mut Commands,
    units: &mut Units,
    models: &UnitModels,
    asset_server: &AssetServer,
    players: &OtherPlayers,
    state: &EntityState,
) {
    if let Some(old) = units.entities.remove(&state.id) {
        commands.entity(old).despawn();
    }

    let position = Vec2::new(state.x, state.y);
    let is_unit = !BUILDINGS.contains(&state.card.as_str());
    let side = players.side_of(state.owner.as_deref());
    let e = spawn_model(commands, models, asset_server, &state.card, side, position);
    commands.entity(e).insert((
        Deployed {
            id: state.id,
            owner: state.owner.clone(),
            side,
            is_unit,
            health: state.health,
            max_health: units.highest_health(state.id, state.health),
            position,
        },
        Buffs(state.buffs.clone()),
    ));
    units.entities.insert(state.id, e);
}

/// keeps the drawn units and buildings the same as what the server says
pub fn receive_units(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    mut units: ResMut<Units>,
    players: Res<OtherPlayers>,
    mut deployed: Query<&mut Deployed>,
    models: Res<UnitModels>,
    asset_server: Res<AssetServer>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { entities, .. }) => {
                // a snapshot replaces the known ones
                for old in units.entities.values() {
                    commands.entity(*old).despawn();
                }
                units.entities.clear();
                for state in entities {
                    add_entity(&mut commands, &mut units, &models, &asset_server, &players, state);
                }
            }
            ServerMsg::Game(GameEvent::EntitiesAppeared { entities }) => {
                for state in entities {
                    add_entity(&mut commands, &mut units, &models, &asset_server, &players, state);
                }
            }
            ServerMsg::Game(GameEvent::EntitiesUpdated { entities }) => {
                for update in entities {
                    let position = Vec2::new(update.x, update.y);
                    let Some(&e) = units.entities.get(&update.id) else {
                        continue;
                    };
                    commands.entity(e).insert(Buffs(update.buffs.clone()));
                    let health = update.health;
                    let max_health = units.highest_health(update.id, health);
                    if let Ok(mut d) = deployed.get_mut(e) {
                        d.update(position, health, max_health);
                    } else {
                        // spawned in this same frame: not in the query yet
                        commands.entity(e).entry::<Deployed>().and_modify(move |mut d| {
                            d.update(position, health, max_health);
                        });
                    }
                }
            }
            ServerMsg::Game(GameEvent::EntitiesHidden { ids }) => {
                for id in ids {
                    if let Some(e) = units.entities.remove(id) {
                        commands.entity(e).despawn();
                    }
                }
            }
            ServerMsg::Game(GameEvent::EntitiesRemoved { ids }) => {
                for id in ids {
                    if let Some(e) = units.entities.remove(id) {
                        commands.entity(e).despawn();
                    }
                    units.max_health.remove(id);
                }
            }
            _ => {}
        }
    }
}

/// how fast a drawn unit catches up with its position on the server
const FOLLOW_SPEED: f32 = 12.0;

/// glide each deployed entity to its server position instead of jumping
pub fn move_units(time: Res<Time>, mut units: Query<(&Deployed, &mut Transform)>) {
    for (deployed, mut transform) in units.iter_mut() {
        let goal = Vec3::new(deployed.position.x, 0.0, deployed.position.y);
        if transform.translation == goal {
            // nothing to recompute for still entities
            continue;
        }
        let t = 1.0 - (-FOLLOW_SPEED * time.delta_secs()).exp();
        transform.translation = transform.translation.lerp(goal, t);
    }
}

pub struct DeployedPlugin;

impl Plugin for DeployedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Units>()
            .init_resource::<UnitModels>()
            .add_systems(
                Update,
                (
                    receive_units.in_set(FrameSet::Receive).after(receive_players),
                    move_units.in_set(FrameSet::Show),
                ),
            );
    }
}
