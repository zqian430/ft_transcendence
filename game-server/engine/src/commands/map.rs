
use game_protocol::GameEvent;
use crate::map::Map;

pub fn get_map(map: &Map) -> GameEvent {
    GameEvent::MapData {
        map: map.to_protocol(),
    }
}
