use crate::{
    coords::Coords,
    direction::{self, Direction},
    warehouse_coords::WarehouseCoords,
};
use std::{fmt::Debug, panic::Location};

pub struct Path {
    pub start: PathTerminus,
    pub end: PathTerminus,
    pub steps: usize,
}

impl Debug for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}-{} -> {}-{} :: {}",
            self.start.direction,
            self.start.door_idx,
            self.end.direction,
            self.end.door_idx,
            self.steps
        )
    }
}

impl Path {
    pub fn opposte_end(&self, terminus: &PathTerminus) -> Option<PathTerminus> {
        if &self.start == terminus {
            return Some(self.end.clone());
        }
        if &self.end == terminus {
            return Some(self.start.clone());
        }
        println!(
            "No opposite end for terminus {:?} in path {:?}",
            terminus, self
        );
        return None;
    }

    pub fn has_terminus(&self, terminus: &PathTerminus) -> bool {
        return &self.start == terminus || &self.end == terminus;
    }

    pub fn termini(&self) -> PathTermini {
        return PathTermini {
            loc_a: self.start.clone(),
            loc_b: self.end.clone(),
        };
    }

    pub fn new(
        start_door_idx: i32,
        start_dir: Direction,
        end_door_idx: i32,
        end_dir: Direction,
        n_steps: usize,
    ) -> Self {
        return Path {
            start: PathTerminus {
                direction: start_dir,
                door_idx: start_door_idx,
            },
            end: PathTerminus {
                direction: end_dir,
                door_idx: end_door_idx,
            },
            steps: n_steps,
        };
    }
}

#[derive(PartialEq, Eq, Hash, Clone)]
pub struct PathTerminus {
    pub direction: Direction,
    pub door_idx: i32,
}

impl PathTerminus {
    pub fn to_warehouse_coords(&self, room_coords: Coords) -> WarehouseCoords {
        return WarehouseCoords::from_terminus(self, room_coords);
    }
}

impl Debug for PathTerminus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.direction, self.door_idx)
    }
}

#[derive(Eq, Hash)]
pub struct PathTermini {
    loc_a: PathTerminus,
    loc_b: PathTerminus,
}

impl PartialEq for PathTermini {
    fn eq(&self, other: &Self) -> bool {
        return (self.loc_a == other.loc_a && self.loc_b == other.loc_b)
            || (self.loc_a == other.loc_b && self.loc_b == other.loc_a);
    }
}

impl From<(&PathTerminus, &PathTerminus)> for PathTermini {
    fn from(value: (&PathTerminus, &PathTerminus)) -> Self {
        return PathTermini {
            loc_a: value.0.clone(),
            loc_b: value.1.clone(),
        };
    }
}
