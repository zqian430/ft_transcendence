use super::GameId;

/// Game Id generator
#[derive(Default)]
pub struct GameIdCounter {
    next: u64,
}

impl GameIdCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_id(&mut self) -> GameId {
        let id = GameId(self.next);
        self.next += 1;
        id
    }
}
