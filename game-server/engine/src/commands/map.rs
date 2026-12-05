
use crate::map::Map;

pub fn get_map() {
    // TODO: Get saved map
    let map = Map::new(48, 48, 6);
    map.display("map.png");
}
