
use crate::Card;
use crate::constants::HAND_SIZE;

#[derive(Debug, Clone)]
pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    pub fn new(cards: Vec<Card>) -> Self {
        Deck { cards }
    }

    /// playable cards: the first `HAND_SIZE` of the deck
    pub fn hand(&self) -> &[Card] {
        &self.cards[..self.cards.len().min(HAND_SIZE)]
    }

    /// index of the card named `name` in the hand, if it is there
    pub fn hand_index(&self, name: &str) -> Option<usize> {
        self.hand().iter().position(|c| c.name == name)
    }

    /// remove the card at `index` and put it back at the end of the deck
    pub fn cycle(&mut self, index: usize) {
        if index < self.cards.len() {
            let card = self.cards.remove(index);
            self.cards.push(card);
        }
    }
}
