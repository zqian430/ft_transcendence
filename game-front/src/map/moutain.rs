#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mountain {
    A,
    AGrass,
    AGrassTrees,
    B,
    BGrass,
    BGrassTrees,
    C,
    CGrass,
    CGrassTrees,
}

impl Mountain {
    pub const ALL: &'static [Mountain] = &[
        Mountain::A,
        Mountain::AGrass,
        Mountain::AGrassTrees,
        Mountain::B,
        Mountain::BGrass,
        Mountain::BGrassTrees,
        Mountain::C,
        Mountain::CGrass,
        Mountain::CGrassTrees,
    ];

    pub const fn asset_path(self) -> &'static str {
        match self {
            Mountain::A => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_A.gltf"
            }
            Mountain::AGrass => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_A_grass.gltf"
            }
            Mountain::AGrassTrees => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_A_grass_trees.gltf"
            }
            Mountain::B => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_B.gltf"
            }
            Mountain::BGrass => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_B_grass.gltf"
            }
            Mountain::BGrassTrees => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_B_grass_trees.gltf"
            }
            Mountain::C => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_C.gltf"
            }
            Mountain::CGrass => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_C_grass.gltf"
            }
            Mountain::CGrassTrees => {
                "KayKit_Medieval/Assets/gltf/decoration/nature/mountain_C_grass_trees.gltf"
            }
        }
    }
}
