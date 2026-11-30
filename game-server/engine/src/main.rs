
use game_engine::map::Map;

fn main() {
    let w = 32;
    let h = 32;

    let map = Map::new(w, h);
    map.print();
}
