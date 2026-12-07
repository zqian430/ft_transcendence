
use hexx::{hex, Hex, Vec2};

pub const SQRT3: f32 = 1.732_050_8;

/// world position of the center of `h`
pub fn hex_to_world(h: Hex) -> Vec2 {
    Vec2::new(
        SQRT3 * (h.x as f32 + 0.5 * (h.y & 1) as f32),
        1.5 * h.y as f32,
    )
}

/// hex containing the world position `p`
pub fn world_to_hex(p: Vec2) -> Hex {
    // world -> fractional axial (cube) coordinates
    let q = SQRT3 / 3.0 * p.x - p.y / 3.0;
    let r = 2.0 / 3.0 * p.y;
    let s = -q - r;

    // cube rounding
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }

    // axial -> odd-r offset
    let row = rr as i32;
    let col = rq as i32 + (row - (row & 1)) / 2;
    hex(col, row)
}

/// hexagonal norm of an offset from a hex center: 0.0 at the center, 1.0 on the border
pub fn hex_norm(local: Vec2) -> f32 {
    let a = local.x.abs();
    let b = (0.5 * local.x + 0.866 * local.y).abs();
    let c = (0.5 * local.x - 0.866 * local.y).abs();
    a.max(b).max(c) / 0.866
}
