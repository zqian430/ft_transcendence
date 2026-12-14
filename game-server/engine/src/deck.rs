use std::collections::HashMap;
use std::time::Instant;

use crate::card::boost_card;
use crate::constants::HAND_SIZE;
use crate::card::{Card, CardRarity};

#[derive(Debug, Clone)]
pub struct Deck {
    /// base stats of the cards, the level is applied when a card is drawn
    pub all_cards: Vec<Card>,
    pub current_cards: Vec<Card>,
    /// level of each card, cards missing from the map are level 1
    card_levels: HashMap<String, u8>,
    pub upgrade_unlocked: bool,
    /// card being upgraded and when its upgrade ends
    pub upgrade_in_progress: Option<(String, Instant)>,
}

impl Deck {
    pub fn new(cards: Vec<Card>) -> Result<Self, String> {
        if cards.len() != 2 * HAND_SIZE {
            return Err(format!("deck must contain {} cards", 2 * HAND_SIZE));
        }

        let mut deck = Deck {
            all_cards: cards,
            current_cards: Vec::new(),
            card_levels: HashMap::new(),
            upgrade_unlocked: false,
            upgrade_in_progress: None,
        };
        deck.refresh();

        Ok(deck)
    }

    pub fn hand(&self) -> &[Card] {
        &self.current_cards
    }

    pub fn get_hand_names(&self) -> Vec<String> {
        let mut res = Vec::new();
        for card in self.current_cards.iter() {
            res.push(card.name.clone());
        }

        res
    }

    /// index of the card named `name` in the hand, if it is there
    pub fn hand_index(&self, name: &str) -> Option<usize> {
        self.hand().iter().position(|c| c.name == name)
    }

    pub fn hand_contains_card(&self, name: &str) -> Option<&Card> {
        self.hand().iter().find(|c| c.name == name)
    }

    pub fn deck_contains_card(&self, card_name: &str) -> bool {
        self.all_cards.iter().any(|c| c.name == card_name)
    }

    pub fn get_card_level(&self, card_name: &str) -> u8 {
        self.card_levels.get(card_name).copied().unwrap_or(1)
    }

    pub fn level_up_card(&mut self, card_name: &str) -> u8 {
        let level = self.get_card_level(card_name) + 1;
        self.card_levels.insert(card_name.to_string(), level);
        level
    }

    /// card of the deck with the stats of its current level
    pub fn boosted_card(&self, card_name: &str) -> Option<Card> {
        let base_card = self.all_cards.iter().find(|c| c.name == card_name)?;
        Some(Card {
            card_type: boost_card(&base_card.card_type, self.get_card_level(card_name)),
            ..base_card.clone()
        })
    }

    pub fn cycle(&mut self, card_name: String) {
        self.current_cards.retain(|c| c.name != card_name);
    }

    // refresh deck
    pub fn refresh(&mut self) {
        let mut new_cards = Vec::new();
        let mut possible_new_cards = self.all_cards.clone();

        // Get new hand cards
        for _ in 0..HAND_SIZE {
            let mut new_card = get_new_refresh_card(possible_new_cards.clone());

            // Delete new card from possible cards
            possible_new_cards.retain(|card| card.name != new_card.name);

            // Add new card to hand, with it's level stats
            new_card.card_type = boost_card(&new_card.card_type, self.get_card_level(&new_card.name));
            new_cards.push(new_card);
        }

        self.current_cards = new_cards;
    }
}

fn get_new_refresh_card(possible_new_cards: Vec<Card>) -> Card {
    // Get possible rarity choices
    let (ratio_cards, proba_max) = get_ratios_rarity_cards(possible_new_cards);
    let proba = rand::random_range(0.0..proba_max);

    let mut index = 0;
    let mut cur_ratio = ratio_cards[index].0;

    // Get chosen rarity cards
    while proba >= cur_ratio && index + 1 < ratio_cards.len() {
        index += 1;
        cur_ratio += ratio_cards[index].0;
    }

    // Chose new card
    let cards = ratio_cards[index].1.clone();
    let card_index = rand::random_range(0..cards.len());

    cards[card_index].clone()
}

fn get_ratios_rarity_cards(cards: Vec<Card>) -> (Vec<(f64, Vec<Card>)>, f64) {
    let mut ratio_cards = Vec::new();
    let mut proba_max = 0.0;

    let all_rarity = [
        CardRarity::Common,
        CardRarity::Rare,
        CardRarity::Epic,
        CardRarity::Legendary,
    ];

    for rarity in all_rarity.iter() {
        // Get rarity apparition cards
        let apparition: Vec<Card> = cards
            .iter()
            .filter(|card| &card.rarity == rarity)
            .cloned()
            .collect();

        // Add cards if some are present
        if apparition.len() != 0 {
            let ratio = rarity.get_proba_ratio();
            ratio_cards.push((ratio, apparition));
            proba_max += ratio;
        }
    }

    (ratio_cards, proba_max)
}
