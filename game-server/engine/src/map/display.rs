
use hexx::{hex, Hex};
use image::{Rgb, RgbImage};
use game_protocol::CellTerrain;
use super::map::Map;

const SQRT3: f32 = 1.732_050_8;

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

                let h = pixel_to_hex(x, y, size);
                let Some(cell) = self.cells.get(&h) else {
                    continue;
                };

                // Centre de cet hexagone, puis position locale dans l'hexagone
                let hx = size * SQRT3 * (h.x as f32 + 0.5 * (h.y & 1) as f32);
                let hy = size * 1.5 * h.y as f32;
                let lx = (x - hx) / size;
                let ly = (y - hy) / size;

                let mut color = if self.bases.contains(&h) {
                    Rgb([220, 30, 30])
                } else {
                    ground_color(cell.get_terrain())
                };

                // Contour de l'hexagone
                if hex_norm(lx, ly) > 0.93 {
                    color = darken(color, 0.65);
                }

                img.put_pixel(px, py, color);
            }
        }

        img.save(filename).unwrap();
    }
}

fn pixel_to_hex(x: f32, y: f32, size: f32) -> Hex {
    let q = (SQRT3 / 3.0 * x - y / 3.0) / size;
    let r = (2.0 / 3.0 * y) / size;
    let s = -q - r;

    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }

    let row = rr as i32;
    let col = rq as i32 + (row - (row & 1)) / 2;

    hex(col, row)
}

fn hex_norm(lx: f32, ly: f32) -> f32 {
    let a = lx.abs();
    let b = (0.5 * lx + 0.866 * ly).abs();
    let c = (0.5 * lx - 0.866 * ly).abs();
    a.max(b).max(c) / 0.866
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
