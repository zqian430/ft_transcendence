
use hexx::{hex, Hex};
use image::{Rgb, RgbImage};
use super::map::Map;
use super::cell::{CellTerrain};

const SQRT3: f32 = 1.732_050_8;

impl Map {
	pub fn display(&self) {
        let size = 28.0_f32; // rayon d'un hexagone en pixels (plus grand = plus de détails)

        let img_w = (size * SQRT3 * (self.width as f32 + 0.5)).ceil() as u32;
        let img_h = (size * (1.5 * (self.height as f32 - 1.0) + 2.0)).ceil() as u32;
        let mut img = RgbImage::from_pixel(img_w, img_h, Rgb([20, 20, 20]));

        for py in 0..img_h {
            for px in 0..img_w {
                // Origine = centre de l'hexagone (0, 0)
                let x = px as f32 - size * SQRT3 / 2.0;
                let y = py as f32 - size;

                let h = pixel_to_hex(x, y, size);
                let Some(cell) = self.cells.get(&h) else { continue };

                // Centre de cet hexagone, puis position locale dans l'hexagone
                let hx = size * SQRT3 * (h.x as f32 + 0.5 * (h.y & 1) as f32);
                let hy = size * 1.5 * h.y as f32;
                let lx = (x - hx) / size;
                let ly = (y - hy) / size;

                let mut color = if self.bases.contains(&h) {
				    Rgb([220, 30, 30])
				} else {
				    render_pixel(cell.get_terrain(), lx, ly)
				};

                // Contour de l'hexagone
                if hex_norm(lx, ly) > 0.93 {
                    color = darken(color, 0.65);
                }

                img.put_pixel(px, py, color);
            }
        }

        img.save("map.png").unwrap();
    }
}

/// Pixel -> hexagone qui le contient (layout pointe en haut).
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

    // Axial (q, r) -> colonne/ligne rectangulaire ("odd-r"), qui correspond
    // aux clés (x, y) utilisées à la création de la map.
    let row = rr as i32;
    let col = rq as i32 + (row - (row & 1)) / 2;

    hex(col, row)
}

/// 0 au centre de l'hexagone, 1 sur son bord.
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
    }
}

/// Couleur d'un point (lx, ly) de l'hexagone : fond + motif éventuel.
fn render_pixel(terrain: &CellTerrain, lx: f32, ly: f32) -> Rgb<u8> {
    let ground = ground_color(terrain);
    match terrain {
        CellTerrain::Forest => pines(lx, ly).unwrap_or(ground),
        CellTerrain::Mountain => mountains(lx, ly).unwrap_or(ground),
        _ => ground,
    }
}

/// Triangle isocèle : sommet (ax, ay), base à `base_y`, demi-largeur `hw` à la base.
/// Renvoie la profondeur relative (0 au sommet, 1 à la base) si le point est dedans.
fn in_triangle(lx: f32, ly: f32, ax: f32, ay: f32, base_y: f32, hw: f32) -> Option<f32> {
    if ly < ay || ly > base_y {
        return None;
    }
    let t = (ly - ay) / (base_y - ay);
    if (lx - ax).abs() <= hw * t {
        Some(t)
    } else {
        None
    }
}

/// Un sapin centré en (cx, cy), à l'échelle `s`.
fn pine(lx: f32, ly: f32, cx: f32, cy: f32, s: f32) -> Option<Rgb<u8>> {
    // Tronc
    if (lx - cx).abs() <= 0.05 * s && ly >= cy + 0.18 * s && ly <= cy + 0.30 * s {
        return Some(Rgb([100, 60, 25]));
    }
    // Étage du bas (plus large, plus sombre)
    if in_triangle(lx, ly, cx, cy - 0.20 * s, cy + 0.20 * s, 0.30 * s).is_some() {
        return Some(if lx < cx { Rgb([25, 105, 40]) } else { Rgb([15, 80, 30]) });
    }
    // Étage du haut (plus clair)
    if in_triangle(lx, ly, cx, cy - 0.40 * s, cy + 0.00 * s, 0.22 * s).is_some() {
        return Some(if lx < cx { Rgb([45, 140, 55]) } else { Rgb([30, 115, 45]) });
    }
    None
}

/// 3 sapins, dessinés de l'arrière vers l'avant.
fn pines(lx: f32, ly: f32) -> Option<Rgb<u8>> {
    let trees = [(0.0, -0.12, 1.0), (-0.40, 0.12, 0.9), (0.40, 0.12, 0.9)];
    let mut result = None;
    for (cx, cy, s) in trees {
        if let Some(c) = pine(lx, ly, cx, cy, s) {
            result = Some(c); // le dernier dessiné recouvre les précédents
        }
    }
    result
}

/// Un pic rocheux avec calotte de neige dentelée.
fn peak(lx: f32, ly: f32, ax: f32, ay: f32, base_y: f32, hw: f32) -> Option<Rgb<u8>> {
    let t = in_triangle(lx, ly, ax, ay, base_y, hw)?;
    let light_side = lx < ax;

    // Ligne de neige en dents de scie
    let zig = ((lx * 9.0).floor() as i32).rem_euclid(2) as f32 * 0.06;
    let snow_line = 0.27 + zig;

    Some(if t < snow_line {
        if light_side { Rgb([255, 255, 255]) } else { Rgb([205, 215, 230]) }
    } else if light_side {
        Rgb([155, 150, 145])
    } else {
        Rgb([95, 92, 98])
    })
}

/// 1 grand pic devant, 2 petits derrière.
fn mountains(lx: f32, ly: f32) -> Option<Rgb<u8>> {
    // (sommet x, sommet y, base y, demi-largeur) : du fond vers l'avant
    let peaks = [
        (0.45, -0.05, 0.5, 0.35),
        (-0.42, -0.20, 0.5, 0.40),
        (0.0, -0.60, 0.5, 0.62),
    ];
    let mut result = None;
    for (ax, ay, base, hw) in peaks {
        if let Some(c) = peak(lx, ly, ax, ay, base, hw) {
            result = Some(c);
        }
    }
    result
}
