#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tree {
    ASmall,
    ALarge,
    BSmall,
    BLarge,
}

impl Tree {
    pub const ALL: &'static [Tree] = &[Tree::ASmall, Tree::ALarge, Tree::BSmall, Tree::BLarge];

    pub const fn asset_path(self) -> &'static str {
        match self {
            Tree::ASmall => "KayKit_Medieval/Assets/gltf/decoration/nature/trees_A_small.gltf",
            Tree::ALarge => "KayKit_Medieval/Assets/gltf/decoration/nature/trees_A_large.gltf",
            Tree::BSmall => "KayKit_Medieval/Assets/gltf/decoration/nature/trees_B_small.gltf",
            Tree::BLarge => "KayKit_Medieval/Assets/gltf/decoration/nature/trees_B_large.gltf",
        }
    }
}
