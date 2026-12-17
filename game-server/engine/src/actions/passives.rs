use std::time::{Duration, Instant};

use game_protocol::{GameEvent, PassiveTree};

use super::Responses;
use crate::errors::Error;
use crate::exchange::EventTarget;
use crate::passives::find_passive;
use crate::player::{Player, PlayerId};

/// pay the unlock cost of the tree to be able to upgrade passives
pub fn unlock_passive_tree(
    player: PlayerId,
    datas: &mut Player,
    tree: &PassiveTree,
) -> Result<Responses, Error> {
    if datas.passives.unlocked {
        return Err(Error::PassiveTreeAlreadyUnlocked);
    }
    if !datas.can_pay_carbs(tree.unlock_cost) {
        return Err(Error::NotEnoughCarbsForUpgrade(
            datas.convert_carbs_for_client(),
            tree.unlock_cost,
        ));
    }

    datas.pay_carbs(tree.unlock_cost);
    datas.passives.unlocked = true;

    Ok(vec![
        (
            EventTarget::Player(player),
            GameEvent::PassiveTreeUnlocked {},
        ),
        (EventTarget::Player(player), datas.carbs_changed_event()),
    ])
}

/// start upgrading the passive `node_name`, only one passive upgrade at a time
/// `now`: time of the current tick (GameClock)
pub fn upgrade_passive(
    player: PlayerId,
    datas: &mut Player,
    tree: &PassiveTree,
    node_name: String,
    now: Instant,
) -> Result<Responses, Error> {
    if !datas.passives.unlocked {
        return Err(Error::PassiveTreeLocked);
    }
    if let Some((upgrading, _)) = &datas.passives.in_progress {
        return Err(Error::PassiveUpgradeInProgress(upgrading.clone()));
    }

    // Find the passive and its parent in the tree
    let Some((node, parent)) = find_passive(tree, &node_name) else {
        return Err(Error::UnknownPassive(node_name));
    };
    if datas.passives.completed.contains(&node_name) {
        return Err(Error::PassiveAlreadyCompleted(node_name));
    }

    // A root has no parent: nothing to check
    // Otherwise the parent must be in the passives the player has completed
    if let Some(parent) = parent
        && !datas
            .passives
            .completed
            .iter()
            .any(|completed| completed == parent)
    {
        return Err(Error::PassiveParentNotCompleted(
            node_name,
            parent.to_string(),
        ));
    }

    // Pay the upgrade
    if !datas.can_pay_carbs(node.cost) {
        return Err(Error::NotEnoughCarbsForUpgrade(
            datas.convert_carbs_for_client(),
            node.cost,
        ));
    }
    datas.pay_carbs(node.cost);

    // Start the upgrade, it ends in finish_passive_upgrade
    let duration = Duration::from_secs(node.duration as u64);
    datas.passives.in_progress = Some((node_name.clone(), now + duration));

    Ok(vec![
        (
            EventTarget::Player(player),
            GameEvent::PassiveUpgradeStarted {
                node: node_name,
                duration: node.duration,
            },
        ),
        (EventTarget::Player(player), datas.carbs_changed_event()),
    ])
}
