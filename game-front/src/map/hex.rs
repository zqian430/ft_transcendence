// sqrt(3)/2 because of HexLayout::pointy() and his insane calculation
pub const TILE_SCALE: f32 = 0.866_025_4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HexagonBase {
    HexGrass,
    HexGrassBottom,
    HexGrassSlopedHigh,
    HexGrassSlopedLow,
    HexWater,
    HexMud,
    HexDesert,
}

impl HexagonBase {
    pub const ALL: &'static [HexagonBase] = &[
        HexagonBase::HexGrass,
        HexagonBase::HexGrassBottom,
        HexagonBase::HexGrassSlopedHigh,
        HexagonBase::HexGrassSlopedLow,
        HexagonBase::HexWater,
        HexagonBase::HexMud,
        HexagonBase::HexDesert,
    ];

    pub const fn asset_path(self) -> &'static str {
        match self {
            HexagonBase::HexGrass => "KayKit_Medieval/Assets/gltf/tiles/base/hex_grass.gltf",
            HexagonBase::HexGrassBottom => {
                "KayKit_Medieval/Assets/gltf/tiles/base/hex_grass_bottom.gltf"
            }
            HexagonBase::HexGrassSlopedHigh => {
                "KayKit_Medieval/Assets/gltf/tiles/base/hex_grass_sloped_high.gltf"
            }
            HexagonBase::HexGrassSlopedLow => {
                "KayKit_Medieval/Assets/gltf/tiles/base/hex_grass_sloped_low.gltf"
            }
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
    pub const ALL: &'static [HexagonCoast] = &[
        HexagonCoast::CoastA,
        HexagonCoast::CoastB,
        HexagonCoast::CoastC,
        HexagonCoast::CoastD,
        HexagonCoast::CoastE,
    ];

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
