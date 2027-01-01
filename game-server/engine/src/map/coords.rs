use hexx::{Hex, HexLayout, HexOrientation, OffsetHexMode, Vec2};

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
