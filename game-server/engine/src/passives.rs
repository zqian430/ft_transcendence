use std::collections::HashSet;
use std::sync::Arc;

use bevy_ecs::prelude::Resource;
use game_protocol::{PassiveBonus, PassiveNode, PassiveTree};

use crate::player::{ModifierType, StatModifier};

#[derive(Resource)]
pub struct Passives(pub Arc<PassiveTree>);

/// parses the passive tree
pub fn parse_passive_tree(json: &str) -> Result<PassiveTree, String> {
    let tree: PassiveTree =
        serde_json::from_str(json).map_err(|err| format!("passive tree: {err}"))?;

    let mut names = HashSet::new();
    if let Some((node, _)) = get_all_passives(&tree)
        .into_iter()
        .find(|(node, _)| !names.insert(&node.name))
    {
        return Err(format!("passive {} is defined twice", node.name));
    }
    Ok(tree)
}

/// every passive of the tree with the name of its parent (None for a root)
fn get_all_passives(tree: &PassiveTree) -> Vec<(&PassiveNode, Option<&str>)> {
    let mut all = Vec::new();
    let mut to_visit: Vec<(&PassiveNode, Option<&str>)> =
        tree.nodes.iter().map(|node| (node, None)).collect();
    while let Some((node, parent)) = to_visit.pop() {
        to_visit.extend(
            node.children
                .iter()
                .map(|child| (child, Some(node.name.as_str()))),
        );
        all.push((node, parent));
    }
    all
}

/// passive named `name` and the name of its parent (None for a root)
pub fn find_passive<'a>(
    tree: &'a PassiveTree,
    name: &str,
) -> Option<(&'a PassiveNode, Option<&'a str>)> {
    get_all_passives(tree)
        .into_iter()
        .find(|(node, _)| node.name == name)
}

/// permanent stat modifier given by a completed passive, neutral for the other stats
pub fn passive_modifier(node: &PassiveNode) -> StatModifier {
    let mut modifier = StatModifier {
        source: ModifierType::Passive(node.name.clone()),
        elixir_multiplier: 1.0,
        damage_reduction: 0.0,
        elixir_flat_bonus: 0,
        max_elixir_bonus: 0,
        vision_bonus: 0,
        expires_at: None,
    };
    match node.bonus {
        PassiveBonus::ElixirMultiplier(value) => modifier.elixir_multiplier = value,
        PassiveBonus::ElixirFlat(value) => modifier.elixir_flat_bonus = value,
        PassiveBonus::DamageReduction(value) => modifier.damage_reduction = value,
        PassiveBonus::MaxElixir(value) => modifier.max_elixir_bonus = value,
        PassiveBonus::CardVision(value) => modifier.vision_bonus = value,
    }
    modifier
}
