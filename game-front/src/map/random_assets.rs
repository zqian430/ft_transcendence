use crate::map::tree::Tree;
use crate::map::moutain::Mountain;

pub fn random_tree(hex: hexx::Hex) -> Tree {
    let mut h = (hex.x as u32).wrapping_mul(0x9E37_79B1) ^ (hex.y as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    Tree::ALL[(h as usize) % Tree::ALL.len()]
}

pub fn random_moutain(hex: hexx::Hex) -> Mountain {
    let mut h = (hex.x as u32).wrapping_mul(0x9E37_79B1) ^ (hex.y as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    Mountain::ALL[(h as usize) % Tree::ALL.len()]
}
