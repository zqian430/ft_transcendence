
use game_engine::map::Map;

fn main() {
    let w = 64;
    let h = 64;

    let map = Map::new(w, h, 6);
    map.display("final_map.png");
}
