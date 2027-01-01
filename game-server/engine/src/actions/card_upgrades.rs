use std::time::Instant;

use game_protocol::GameEvent;

use super::Responses;
use crate::constants::{
    CARD_UPGRADE_BASE_COST, CARD_UPGRADE_COST_MULTIPLIER, CARD_UPGRADE_DURATION_PER_LEVEL,
    CARD_UPGRADE_UNLOCK_COST, MAX_CARD_LEVEL,
};
use crate::errors::Error;
use crate::exchange::EventTarget;
use crate::player::{Player, PlayerId};

/// pay CARD_UPGRADE_UNLOCK_COST carbs to be able to upgrade cards
pub fn unlock_card_upgrade(player: PlayerId, datas: &mut Player) -> Result<Responses, Error> {
    if datas.deck.upgrade_unlocked {
        return Err(Error::UpgradeAlreadyUnlocked);
    }
    if !datas.can_pay_carbs(CARD_UPGRADE_UNLOCK_COST) {
        return Err(Error::NotEnoughCarbsForUpgrade(
            datas.convert_carbs_for_client(),
            CARD_UPGRADE_UNLOCK_COST,
        ));
    }

    datas.pay_carbs(CARD_UPGRADE_UNLOCK_COST);
    datas.deck.upgrade_unlocked = true;

    Ok(vec![
        (
            EventTarget::Player(player),
            GameEvent::CardUpgradeUnlocked {},
        ),
        (EventTarget::Player(player), datas.carbs_changed_event()),
    ])
}

/// carbs cost to upgrade a card to `target_level`
fn upgrade_cost(target_level: u8) -> u32 {
    CARD_UPGRADE_BASE_COST * CARD_UPGRADE_COST_MULTIPLIER.pow(target_level as u32 - 1)
}

/// start upgrading `card` to its next level, only one upgrade at a time
/// `now`: time of the current tick (GameClock)
pub fn upgrade_card(
    player: PlayerId,
    datas: &mut Player,
    card: String,
    now: Instant,
) -> Result<Responses, Error> {
    if !datas.deck.upgrade_unlocked {
        return Err(Error::UpgradeLocked);
    }
    if let Some((upgrading_card, _)) = &datas.deck.upgrade_in_progress {
        return Err(Error::UpgradeInProgress(upgrading_card.clone()));
    }
    if !datas.deck.deck_contains_card(&card) {
        return Err(Error::CardNotInDeck(card));
    }

    let current_level = datas.deck.get_card_level(&card);
    if current_level >= MAX_CARD_LEVEL {
        return Err(Error::MaxCardLevel(card));
    }

    // Pay the upgrade
    let target_level = current_level + 1;
    let cost = upgrade_cost(target_level);
    if !datas.can_pay_carbs(cost) {
        return Err(Error::NotEnoughCarbsForUpgrade(
            datas.convert_carbs_for_client(),
            cost,
        ));
    }
    datas.pay_carbs(cost);

    // Start the upgrade, it ends in finish_card_upgrade
    let duration = CARD_UPGRADE_DURATION_PER_LEVEL * target_level as u32;
    datas.deck.upgrade_in_progress = Some((card.clone(), now + duration));

    Ok(vec![
        (
            EventTarget::Player(player),
            GameEvent::CardUpgradeStarted {
                card,
                level: target_level,
                duration: duration.as_secs() as u16,
            },
        ),
        (EventTarget::Player(player), datas.carbs_changed_event()),
    ])
}
