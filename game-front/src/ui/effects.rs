//! The effects the player buys for the rest of the match (game-server calls them "passives").
//! The names, the prices and the bonuses all come from game-server

use bevy::prelude::*;
use game_protocol::{GameEvent, GameMsg, PassiveBonus, PassiveNode, PassivesState, ServerMsg};

use crate::game_state::FrameSet;
use crate::network::FromServer;
use crate::ui::shop::{Offer, spawn_line, spawn_unlock};

/// how far an effect is on the right of the one to buy before it
const INDENT: f32 = 16.0;

/// what the player knows about the effects, as last sent by game-server
#[derive(Resource, Default)]
pub struct Effects {
    unlock_cost: u32,
    /// each effect holds the ones it makes available
    tree: Vec<PassiveNode>,
    /// the player has paid once to be able to buy effects
    unlocked: bool,
    bought: Vec<String>,
    /// only one at a time: its name, and when it is ready, in seconds on the real clock
    in_progress: Option<(String, f64)>,
}

impl Effects {
    fn new(state: &PassivesState, now: f64) -> Self {
        let in_progress = state.in_progress.as_ref();
        Self {
            unlock_cost: state.tree.unlock_cost,
            tree: state.tree.nodes.clone(),
            unlocked: state.unlocked,
            bought: state.completed.clone(),
            in_progress: in_progress.map(|effect| (effect.node.clone(), now + effect.remaining_secs as f64)),
        }
    }

    /// `available`: the player has the effect to buy before this one
    fn offer(&self, effect: &PassiveNode, available: bool) -> Offer {
        match &self.in_progress {
            _ if self.bought.contains(&effect.name) => Offer::Unavailable("Bought".to_string()),
            Some((name, end)) if *name == effect.name => Offer::InProgress(*end),
            // game-server refuses a second effect at the same time: the price only
            None if available => {
                let order = GameMsg::UpgradePassive { node: effect.name.clone() };
                Offer::Buy(format!("Buy {}", effect.cost), order)
            }
            _ => Offer::Unavailable(effect.cost.to_string()),
        }
    }
}

fn describe(bonus: PassiveBonus) -> String {
    let percent = |value: f32| (value * 100.0).round();
    match bonus {
        PassiveBonus::CarbsMultiplier(value) => format!("{:+}% glucide", percent(value - 1.0)),
        // game-server gives glucide once per second
        PassiveBonus::CarbsFlat(value) => format!("{value:+} glucide / s"),
        PassiveBonus::DamageReduction(value) => format!("{:+}% damage taken", percent(-value)),
        PassiveBonus::MaxCarbs(value) => format!("{value:+} max glucide"),
        PassiveBonus::CardVision(value) => format!("{value:+} vision"),
    }
}

fn receive_effects(
    mut messages: MessageReader<FromServer>,
    time: Res<Time<Real>>,
    mut effects: ResMut<Effects>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in messages.read() {
        match message {
            // at the start, and after a reload of the page
            ServerMsg::Game(GameEvent::Snapshot { passives, .. }) => {
                *effects = Effects::new(passives, now);
            }
            ServerMsg::Game(GameEvent::PassiveTreeUnlocked {}) => effects.unlocked = true,
            ServerMsg::Game(GameEvent::PassiveUpgradeStarted { node, duration }) => {
                effects.in_progress = Some((node.clone(), now + *duration as f64));
            }
            ServerMsg::Game(GameEvent::PassiveUpgradeFinished { node }) => {
                effects.in_progress = None;
                effects.bought.push(node.clone());
            }
            _ => {}
        }
    }
}

pub fn spawn_effects(panel: &mut ChildSpawnerCommands, effects: &Effects) {
    if !effects.unlocked {
        spawn_unlock(panel, effects.unlock_cost, GameMsg::UnlockPassiveTree {});
    }
    // also before the unlock: the player sees what they pay for
    spawn_branch(panel, effects, &effects.tree, 0.0, effects.unlocked);
}

/// each effect, followed by the ones it makes available
fn spawn_branch(
    panel: &mut ChildSpawnerCommands,
    effects: &Effects,
    branch: &[PassiveNode],
    indent: f32,
    available: bool,
) {
    for effect in branch {
        let offer = effects.offer(effect, available);
        spawn_line(panel, Val::Px(indent), &effect.name, describe(effect.bonus), offer);
        let bought = effects.bought.contains(&effect.name);
        spawn_branch(panel, effects, &effect.children, indent + INDENT, bought);
    }
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Effects>()
            .add_systems(Update, receive_effects.in_set(FrameSet::Receive));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bonus_is_written_for_the_player() {
        assert_eq!(describe(PassiveBonus::CarbsMultiplier(1.1)), "+10% glucide");
        assert_eq!(describe(PassiveBonus::CarbsFlat(1.0)), "+1 glucide / s");
        assert_eq!(describe(PassiveBonus::DamageReduction(0.1)), "-10% damage taken");
        assert_eq!(describe(PassiveBonus::MaxCarbs(5.0)), "+5 max glucide");
        assert_eq!(describe(PassiveBonus::CardVision(1)), "+1 vision");
    }

    #[test]
    fn an_effect_is_sold_once_and_one_at_a_time() {
        let effect = PassiveNode {
            name: "Carbs I".to_string(),
            cost: 5,
            duration: 20,
            bonus: PassiveBonus::CarbsMultiplier(1.1),
            children: vec![],
        };
        let mut effects = Effects::default();
        assert!(matches!(effects.offer(&effect, true), Offer::Buy(..)));
        assert!(matches!(effects.offer(&effect, false), Offer::Unavailable(price) if price == "5"));

        effects.in_progress = Some(("Armor I".to_string(), 20.0));
        assert!(matches!(effects.offer(&effect, true), Offer::Unavailable(price) if price == "5"));
        effects.in_progress = Some(("Carbs I".to_string(), 20.0));
        assert!(matches!(effects.offer(&effect, true), Offer::InProgress(_)));

        effects.in_progress = None;
        effects.bought.push("Carbs I".to_string());
        assert!(matches!(effects.offer(&effect, true), Offer::Unavailable(text) if text == "Bought"));
    }
}
