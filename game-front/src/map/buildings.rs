#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buildings {
    Bases,
}

impl Buildings {
    pub const ALL: &'static [Buildings] = &[Buildings::Bases];

    pub const fn asset_path(self) -> &'static str {
        match self {
            Buildings::Bases => {
                "KayKit_Medieval/Assets/gltf/buildings/blue/building_castle_blue.gltf"
            }
        }
    }
}
