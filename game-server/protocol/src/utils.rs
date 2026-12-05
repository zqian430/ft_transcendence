
use serde::{Serialize, Deserialize};

// Element
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Fire,
    Water,
    Air,
    Earth,
}
