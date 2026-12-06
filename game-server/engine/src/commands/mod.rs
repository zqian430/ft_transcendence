
mod utils;
pub mod snapshot;
pub mod elements;
pub mod alliance;

pub use snapshot::generate_snapshot;
pub use elements::chose_element;
pub use alliance::{request_alliance, accept_alliance, reject_alliance, break_alliance};
