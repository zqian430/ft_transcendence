use hexx::{Hex, HexLayout, HexOrientation, OffsetHexMode, Vec2};

pub const SQRT3: f32 = 1.732_050_8;

/// pointy-topped hexagons, radius 1, cell (0, 0) at world position (0, 0)
const LAYOUT: HexLayout = HexLayout::pointy();

/// cell at (column, row) of the rectangular map
pub fn hex_at_grid(column: i32, row: i32) -> Hex {
    Hex::from_offset_coordinates([column, row], OffsetHexMode::Odd, HexOrientation::Pointy)
}

/// world position of the center of a cell
pub fn hex_to_world(cell: Hex) -> Vec2 {
    LAYOUT.hex_to_world_pos(cell)
}

/// cell containing a world position
pub fn world_to_hex(position: Vec2) -> Hex {
    LAYOUT.world_pos_to_hex(position)
}

const COS_60: f32 = 0.5;
const SIN_60: f32 = SQRT3 / 2.0;
const CENTER_TO_EDGE: f32 = SIN_60;

/// hexagonal norm of an offset from a hex center: 0.0 at the center, 1.0 on the border
pub fn hex_norm(local: Vec2) -> f32 {
    let side = local.x.abs();
    let diagonal_up = (COS_60 * local.x + SIN_60 * local.y).abs();
    let diagonal_down = (COS_60 * local.x - SIN_60 * local.y).abs();
    side.max(diagonal_up).max(diagonal_down) / CENTER_TO_EDGE
}
