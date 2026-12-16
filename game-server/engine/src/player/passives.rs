use std::time::Instant;

/// progress of a player in the passive tree
#[derive(Debug, Clone, Default)]
pub struct PassiveProgress {
    pub unlocked: bool,
    /// passives whose bonus is active
    pub completed: Vec<String>,
    /// passive being upgraded and when its upgrade ends
    pub in_progress: Option<(String, Instant)>,
}
