//! The levels of the cards, and what the player pays to raise them

use bevy::prelude::*;
use game_protocol::{CardUpgradeState, GameEvent, GameMsg, ServerMsg};

use crate::game_state::FrameSet;
use crate::network::FromServer;
use crate::ui::shop::{Offer, spawn_line, spawn_unlock};

// the prices and the highest level: same values as game-server/engine/src/constants.rs
const UNLOCK_COST: u32 = 8;
const BASE_COST: u32 = 3;
const COST_MULTIPLIER: u32 = 2;
const MAX_LEVEL: u8 = 5;

/// what the player knows about the levels of their cards, as last sent by game-server
#[derive(Resource, Default)]
pub struct CardUpgrades {
    /// the player has paid once to be able to upgrade cards
    unlocked: bool,
    /// every card of the deck
    levels: Vec<(String, u8)>,
    in_progress: Option<Upgrade>,
}

/// only one card at a time
struct Upgrade {
    card: String,
    /// in seconds on the real clock
    end: f64,
}

impl CardUpgrades {
    pub fn level(&self, card: &str) -> u8 {
        self.levels.iter().find(|(name, _)| name == card).map_or(1, |(_, level)| *level)
    }
}

/// None when the card has the highest level
fn next_level_cost(level: u8) -> Option<u32> {
    (level < MAX_LEVEL).then(|| BASE_COST * COST_MULTIPLIER.pow(level as u32))
}

fn receive_upgrades(
    mut messages: MessageReader<FromServer>,
    time: Res<Time<Real>>,
    mut upgrades: ResMut<CardUpgrades>,
) {
    let end = |seconds: u16| time.elapsed_secs_f64() + seconds as f64;
    for FromServer(message) in messages.read() {
        match message {
            // at the start, and after a reload of the page
            ServerMsg::Game(GameEvent::Snapshot { card_upgrades, .. }) => {
                let in_progress = card_upgrades.in_progress.as_ref();
                *upgrades = CardUpgrades {
                    unlocked: card_upgrades.unlocked,
                    levels: card_upgrades.levels.clone(),
                    in_progress: in_progress.map(|CardUpgradeState { card, remaining_secs, .. }| {
                        Upgrade { card: card.clone(), end: end(*remaining_secs) }
                    }),
                };
            }
            ServerMsg::Game(GameEvent::CardUpgradeUnlocked {}) => upgrades.unlocked = true,
            ServerMsg::Game(GameEvent::CardUpgradeStarted { card, duration, .. }) => {
                upgrades.in_progress = Some(Upgrade { card: card.clone(), end: end(*duration) });
            }
            ServerMsg::Game(GameEvent::CardUpgraded { card, level, .. }) => {
                upgrades.in_progress = None;
                for (name, old) in &mut upgrades.levels {
                    if name == card {
                        *old = *level;
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn spawn_card_upgrades(panel: &mut ChildSpawnerCommands, upgrades: &CardUpgrades) {
    if !upgrades.unlocked {
        spawn_unlock(panel, UNLOCK_COST, GameMsg::UnlockCardUpgrade {});
        return;
    }
    for (card, level) in &upgrades.levels {
        let offer = match (next_level_cost(*level), &upgrades.in_progress) {
            (_, Some(upgrade)) if upgrade.card == *card => Offer::InProgress(upgrade.end),
            (None, _) => Offer::Unavailable("Max".to_string()),
            // game-server refuses a second upgrade: the price only
            (Some(cost), Some(_)) => Offer::Unavailable(cost.to_string()),
            (Some(cost), None) => {
                Offer::Buy(format!("Upgrade {cost}"), GameMsg::UpgradeCard { card: card.clone() })
            }
        };
        spawn_line(panel, Val::ZERO, card, format!("Lv {level}"), offer);
    }
}

pub struct CardUpgradesPlugin;

impl Plugin for CardUpgradesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CardUpgrades>()
            .add_systems(Update, receive_upgrades.in_set(FrameSet::Receive));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_level_costs_more_until_the_last_one() {
        let costs: Vec<_> = (1..=MAX_LEVEL).map(next_level_cost).collect();
        assert_eq!(costs, [Some(6), Some(12), Some(24), Some(48), None]);
    }
}
