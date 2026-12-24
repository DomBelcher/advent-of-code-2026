use crate::direction::{self, Direction};

pub struct GridLocation {
    pub grid_coords: Vec<(usize, usize)>,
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
