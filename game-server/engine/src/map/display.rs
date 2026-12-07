
use hexx::Vec2;
use image::{Rgb, RgbImage};
use game_protocol::CellTerrain;
use super::map::Map;
use super::coords::{hex_norm, hex_to_world, world_to_hex, SQRT3};

impl Map {
    pub fn display(&self, filename: &str) {
        let size = 28.0_f32;

        let img_w = (size * SQRT3 * (self.width as f32 + 0.5)).ceil() as u32;
        let img_h = (size * (1.5 * (self.height as f32 - 1.0) + 2.0)).ceil() as u32;
        let mut img = RgbImage::from_pixel(img_w, img_h, Rgb([20, 20, 20]));

        for py in 0..img_h {
            for px in 0..img_w {
                // Origine = centre de l'hexagone (0, 0)
                let x = px as f32 - size * SQRT3 / 2.0;
                let y = py as f32 - size;

                let h = world_to_hex(Vec2::new(x, y) / size);
                let Some(cell) = self.cells.get(&h) else {
                    continue;
                };

                // Centre de cet hexagone, puis position locale dans l'hexagone
                let local = Vec2::new(x, y) / size - hex_to_world(h);

                let mut color = if self.bases.contains(&h) {
                    Rgb([220, 30, 30])
                } else {
                    ground_color(cell.get_terrain())
                };

                // Contour de l'hexagone
                if hex_norm(local) > 0.93 {
                    color = darken(color, 0.65);
                }

                img.put_pixel(px, py, color);
            }
        }

        img.save(filename).unwrap();
    }
}

fn darken(c: Rgb<u8>, f: f32) -> Rgb<u8> {
    Rgb([
        (c[0] as f32 * f) as u8,
        (c[1] as f32 * f) as u8,
        (c[2] as f32 * f) as u8,
    ])
}

fn ground_color(terrain: &CellTerrain) -> Rgb<u8> {
    match terrain {
        CellTerrain::Water => Rgb([30, 70, 160]),
        CellTerrain::Mud => Rgb([139, 69, 19]),
        CellTerrain::Plain => Rgb([144, 238, 144]),
        CellTerrain::Forest => Rgb([85, 160, 75]),
        CellTerrain::Mountain => Rgb([110, 105, 95]),
        CellTerrain::Desert => Rgb([244, 164, 96]),
    }
}
