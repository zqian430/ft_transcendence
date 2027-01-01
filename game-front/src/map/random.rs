//! random choices that only depend on the cell: a cell always looks the same

use hexx::Hex;

// fraction from golden number
const HASH_X_MUL: u32 = 0x9E37_79B1;
//prime from xxHash32
const HASH_Y_MUL: u32 = 0x85EB_CA77;
//const from "lowbias32"
const HASH_FINALIZER_1: u32 = 0x7FEB_352D;
const HASH_FINALIZER_2: u32 = 0x846C_A68B;

fn mix(hex: Hex, salt: u32) -> u32 {
    let mut h = (hex.x as u32).wrapping_mul(HASH_X_MUL)
        ^ (hex.y as u32).wrapping_mul(HASH_Y_MUL)
        ^ salt;
    h ^= h >> 16;
    h = h.wrapping_mul(HASH_FINALIZER_1);
    h ^ (h >> 15)
}

/// chooses one of the models for this cell
pub fn pick(hex: Hex, models: &[&'static str]) -> &'static str {
    models[mix(hex, 0) as usize % models.len()]
}

/// a number from 0 to 1 (never 1); another salt gives another number for the same cell
pub fn hash_hex(hex: Hex, salt: u32) -> f32 {
    let mut h = mix(hex, salt).wrapping_mul(HASH_FINALIZER_2);
    h ^= h >> 16;

    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}
