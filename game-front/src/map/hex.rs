// sqrt(3)/2 because of HexLayout::pointy() and his insane calculation
pub const TILE_SCALE: f32 = 0.866_025_4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HexagonBase {
    HexGrass,
    HexWater,
    HexMud,
    HexDesert,
}

impl HexagonBase {
    pub const fn asset_path(self) -> &'static str {
        match self {
            HexagonBase::HexGrass => "KayKit_Medieval/Assets/gltf/tiles/base/hex_grass.gltf",
            HexagonBase::HexWater => "KayKit_Medieval/Assets/gltf/tiles/base/hex_water.gltf",
            HexagonBase::HexMud => "KayKit_Medieval/Assets/gltf/tiles/base/hex_mud.gltf",
            HexagonBase::HexDesert => {
                "KayKit_Medieval/Assets/gltf/tiles/base/hex_desert.gltf"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HexagonCoast {
    CoastA,
    CoastB,
    CoastC,
    CoastD,
    CoastE,
}

impl HexagonCoast {
    pub const fn asset_path(self) -> &'static str {
        match self {
            HexagonCoast::CoastA => "KayKit_Medieval/Assets/gltf/tiles/coast/hex_coast_A.gltf",
            HexagonCoast::CoastB => "KayKit_Medieval/Assets/gltf/tiles/coast/hex_coast_B.gltf",
            HexagonCoast::CoastC => "KayKit_Medieval/Assets/gltf/tiles/coast/hex_coast_C.gltf",
            HexagonCoast::CoastD => "KayKit_Medieval/Assets/gltf/tiles/coast/hex_coast_D.gltf",
            HexagonCoast::CoastE => "KayKit_Medieval/Assets/gltf/tiles/coast/hex_coast_E.gltf",
        }
    }
}
