use crate::map::tree::Tree;
use crate::map::moutain::Mountain;
use crate::map::plain_decoration::SingleTree;
use crate::map::plain_decoration::SingleRock;

// fraction from golden number
const HASH_X_MUL: u32 = 0x9E37_79B1;
//prime from xxHash32
const HASH_Y_MUL: u32 = 0x85EB_CA77;
//const from "lowbias32"
const HASH_FINALIZER_1: u32 = 0x7FEB_352D;
const HASH_FINALIZER_2: u32 = 0x846C_A68B;

pub fn random_tree(hex: hexx::Hex) -> Tree {
    let mut h = (hex.x as u32).wrapping_mul(HASH_X_MUL) ^ (hex.y as u32).wrapping_mul(HASH_Y_MUL);
    h ^= h >> 16;
    h = h.wrapping_mul(HASH_FINALIZER_1);
    h ^= h >> 15;
    Tree::ALL[(h as usize) % Tree::ALL.len()]
}

pub fn random_moutain(hex: hexx::Hex) -> Mountain {
    let mut h = (hex.x as u32).wrapping_mul(HASH_X_MUL) ^ (hex.y as u32).wrapping_mul(HASH_Y_MUL);
    h ^= h >> 16;
    h = h.wrapping_mul(HASH_FINALIZER_1);
    h ^= h >> 15;
    Mountain::ALL[(h as usize) % Mountain::ALL.len()]
}

pub fn random_rock(hex: hexx::Hex) -> SingleRock {
    let mut h = (hex.x as u32).wrapping_mul(HASH_X_MUL) ^ (hex.y as u32).wrapping_mul(HASH_Y_MUL);
    h ^= h >> 16;
    h = h.wrapping_mul(HASH_FINALIZER_1);
    h ^= h >> 15;
    SingleRock::ALL[(h as usize) % SingleRock::ALL.len()]
}

pub fn random_single_tree(hex: hexx::Hex) -> SingleTree {
    let mut h = (hex.x as u32).wrapping_mul(HASH_X_MUL) ^ (hex.y as u32).wrapping_mul(HASH_Y_MUL);
    h ^= h >> 16;
    h = h.wrapping_mul(HASH_FINALIZER_1);
    h ^= h >> 15;
    SingleTree::ALL[(h as usize) % SingleTree::ALL.len()]
}

pub fn hash_hex(hex: hexx::Hex, salt: u32) -> f32 {
    let mut h = (hex.x as u32).wrapping_mul(HASH_X_MUL)
        ^ (hex.y as u32).wrapping_mul(HASH_Y_MUL)
        ^ salt;

    h ^= h >> 16;
    h = h.wrapping_mul(HASH_FINALIZER_1);
    h ^= h >> 15;
    h = h.wrapping_mul(HASH_FINALIZER_2);
    h ^= h >> 16;

    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}
