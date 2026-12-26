use crate::{coords::Coords, direction::Direction};

pub struct GridLocation {
    pub grid_coords: Vec<Coords>,
    pub direction: Direction,
}

impl GridLocation {
    pub fn move_in_direction(
        &self,
        direction: &Direction,
        room_size: usize,
    ) -> Option<GridLocation> {
        unimplemented!()
    }
}
