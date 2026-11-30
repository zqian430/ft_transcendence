
use fastnoise_lite::*;
use hexx::{hex, Hex};
use std::collections::HashMap;

use super::cell::{Cell, CellKind, CellTerrain};

pub struct Map {
    cells: HashMap<Hex, Cell>,
    width: u8,
    height: u8,
}

impl Map {
    pub fn new(width: u8, height: u8) -> Self {
        // Init noise
        let seed = rand::random();
        let mut noise = FastNoiseLite::with_seed(seed);
        noise.set_noise_type(Some(NoiseType::OpenSimplex2));
        noise.set_frequency(Some(0.1));
        noise.set_fractal_type(Some(FractalType::FBm));
        noise.set_fractal_octaves(Some(6));

        // Setup map
        let mut cells = HashMap::new();
        for x in 0..width {
            for y in 0..height {
                // Get terrain kind
                let terrain = match noise.get_noise_2d(x as f32, y as f32) {
                    n if n < -0.6 => CellTerrain::Water,
                    n if n < -0.2 => CellTerrain::Mud,
                    n if n < 0.2 => CellTerrain::Plain,
                    n if n < 0.6 => CellTerrain::Forest,
                    _ => CellTerrain::Mountain,
                };

                cells.insert(hex(x as i32, y as i32), Cell::new(None, CellKind::Basic, terrain));
            }
        }

        Map {
            cells: cells,
            width: width,
            height: height,
        }
    }

    pub fn contains(&self, cell: Hex) -> bool {
        self.cells.contains_key(&cell)
    }

    pub fn get_cell(&self, cell: Hex) -> Option<&Cell> {
        if !self.contains(cell) {
            None
        } else {
            self.cells.get(&cell)
        }
    }

    pub fn print(&self) {
        for x in 0..self.width {
            for y in 0..self.height {
                let Some(cell) = self.get_cell(hex(x as i32, y as i32)) else {
                    return
                };
                let char = match cell.get_terrain() {
                    &CellTerrain::Water => " ",
                    &CellTerrain::Mud => ".",
                    &CellTerrain::Plain => "|",
                    &CellTerrain::Forest => "#",
                    &CellTerrain::Mountain => "^",
                };
                print!("{}", char);
            }
            println!();
        }
    }

    // pub fn path(&self, start: Hex, end: Hex) -> Result<Vec<Hex>, String> {
    //     // Handle invalid cells
    //     if !self.contains(start) {
    //         return Err(String::from("start does not exist"));
    //     } else if !self.contains(end) {
    //         return Err(String::from("end does not exist"));
    //     }

    //     // Get shortest path
    //     let path = a_star(start, end, |_, next| {
    //         self.get(next).and_then(|c| c.move_cost())
    //     });
    // }
}
