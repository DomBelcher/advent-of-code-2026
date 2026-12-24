use crate::direction::Direction;
use std::fmt::Debug;

pub struct Path {
    pub in_location: Direction,
    pub out_location: Direction,
    pub steps: usize,
}

impl Debug for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} -> {}: {}",
            self.in_location, self.out_location, self.steps
        )
    }
}

impl Path {
    pub fn termini(&self) -> PathTermini {
        return PathTermini {
            loc_a: self.in_location.clone(),
            loc_b: self.out_location.clone(),
        };
    }
}

pub struct PathTerminus {
    pub direction: Direction,
    pub indices: usize,
}

#[derive(Eq, Hash)]
pub struct PathTermini {
    loc_a: Direction,
    loc_b: Direction,
}

impl PartialEq for PathTermini {
    fn eq(&self, other: &Self) -> bool {
        return (self.loc_a == other.loc_a && self.loc_b == other.loc_b)
            || (self.loc_a == other.loc_b && self.loc_b == other.loc_a);
    }
}

impl From<(&Direction, &Direction)> for PathTermini {
    fn from(value: (&Direction, &Direction)) -> Self {
        return PathTermini {
            loc_a: value.0.clone(),
            loc_b: value.1.clone(),
        };
    }
}
