#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buildings {
    Bases,
    Well,
}

impl Buildings {
    pub const ALL: &'static [Buildings] = &[Buildings::Bases, Buildings::Well];

    pub const fn asset_path(self) -> &'static str {
        match self {
            Buildings::Bases => {
                "KayKit_Medieval/Assets/gltf/buildings/blue/building_castle_blue.gltf"
            }
            Buildings::Well => {
                "KayKit_Medieval/Assets/gltf/buildings/yellow/building_well_yellow.gltf"
            }
        }
    }
}
