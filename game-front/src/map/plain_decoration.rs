#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingleRock {
    A,
    B,
    C,
    D,
    E,
}

impl SingleRock {
    pub const ALL: &'static [SingleRock] = &[
        SingleRock::A,
        SingleRock::B,
        SingleRock::C,
        SingleRock::D,
        SingleRock::E,
    ];

    pub const fn asset_path(self) -> &'static str {
        match self {
            SingleRock::A => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/rock_single_A.gltf"
            }
            SingleRock::B => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/rock_single_B.gltf"
            }
            SingleRock::C => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/rock_single_C.gltf"
            }
            SingleRock::D => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/rock_single_D.gltf"
            }
            SingleRock::E => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/rock_single_E.gltf"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingleTree {
    A,
    B,
}

impl SingleTree {
    pub const ALL: &'static [SingleTree] = &[SingleTree::A, SingleTree::B];

    pub const fn asset_path(self) -> &'static str {
        match self {
            SingleTree::A => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/tree_single_A.gltf"
            }
            SingleTree::B => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/tree_single_B.gltf"
            }
        }
    }
}
