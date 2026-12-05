
pub mod map;
pub mod elements;
pub mod alliance;

pub use map::get_map;
pub use elements::chose_element;
pub use alliance::{request_alliance, accept_alliance, refuse_alliance, break_alliance};
