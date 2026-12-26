use std::{fmt::Display, ops::Add};

use crate::direction::Direction;

#[derive(PartialEq, Eq, Hash, Clone, Debug)]
pub struct Coords<D = i64> {
    pub x: D,
    pub y: D,
}

impl Display for Coords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add<&Coords> for &Coords {
    type Output = Coords;

    fn add(self, rhs: &Coords) -> Self::Output {
        return Coords {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        };
    }
}

impl Coords<i64> {
    pub const UP: Coords = Coords { x: -1, y: 0 };
    pub const DOWN: Coords = Coords { x: 1, y: 0 };
    pub const LEFT: Coords = Coords { x: 0, y: -1 };
    pub const RIGHT: Coords = Coords { x: 0, y: 1 };

    pub fn new(x: i64, y: i64) -> Coords {
        return Coords { x, y };
    }

    pub fn step(&self, direction: &Direction) -> Coords {
        let step = match direction {
            Direction::Up => Coords::UP,
            Direction::Down => Coords::DOWN,
            Direction::Left => Coords::LEFT,
            Direction::Right => Coords::RIGHT,
        };
        return self + &step;
    }

    pub fn distance(&self, other: &Coords) -> i64 {
        return (self.x - other.x).abs() + (self.y - other.y).abs();
    }

    pub fn vals(&self) -> (i64, i64) {
        return (self.x, self.y);
    }

    pub fn normal_to(&self, direction: &Direction) -> i64 {
        return match direction {
            Direction::Up => self.y,
            Direction::Down => self.y,
            Direction::Left => self.x,
            Direction::Right => self.x,
        };
    }

    // pub fn span_direction (direction: &Direction) -> Vec<Coords>
}
