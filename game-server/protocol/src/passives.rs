use serde::{Deserialize, Serialize};

/// bonus given by a passive once its upgrade is finished
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(tag = "type", content = "value", deny_unknown_fields)]
pub enum PassiveBonus {
    CarbsMultiplier(f32),
    /// carbs added to each regeneration, before the multiplier
    CarbsFlat(f32),
    /// 0.1 = -10% damage taken
    DamageReduction(f32),
    /// added to maximum carbs
    MaxCarbs(f32),
    /// cells of vision added around the deployed units and buildings
    CardVision(u32),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct PassiveNode {
    pub name: String,
    /// carbs cost
    pub cost: u32,
    ///duration to buy the upgrade in seconds
    pub duration: u16,
    pub bonus: PassiveBonus,

    ///recursive childrens
    #[serde(default)]
    pub children: Vec<PassiveNode>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct PassiveTree {
    pub unlock_cost: u32,
    pub nodes: Vec<PassiveNode>,
}

/// passive being upgraded
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PassiveUpgradeState {
    pub node: String,
    pub remaining_secs: u16,
}

/// what a player knows about his passive tree
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PassivesState {
    pub tree: PassiveTree,
    pub unlocked: bool,
    pub completed: Vec<String>,
    pub in_progress: Option<PassiveUpgradeState>,
}
