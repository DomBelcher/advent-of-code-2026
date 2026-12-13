use std::{fmt::Display, ops::Add};

use crate::instruction::Instruction;

#[derive(PartialEq, Eq, Hash, Clone, Debug)]
pub struct Location {
    pub x: i32,
    pub y: i32,
}

impl Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add<&Location> for &Location {
    type Output = Location;

    fn add(self, rhs: &Location) -> Self::Output {
        return Location {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        };
    }
}

impl Location {
    const UP: Location = Location { x: -1, y: 0 };
    const DOWN: Location = Location { x: 1, y: 0 };
    const LEFT: Location = Location { x: 0, y: -1 };
    const RIGHT: Location = Location { x: 0, y: 1 };

    pub fn new(x: i32, y: i32) -> Location {
        return Location { x, y };
    }

    pub fn step(&self, instruction: &Instruction) -> Location {
        let step = match instruction {
            Instruction::Up => Location::UP,
            Instruction::Down => Location::DOWN,
            Instruction::Left => Location::LEFT,
            Instruction::Right => Location::RIGHT,
        };
        return self + &step;
    }

    pub fn distance(&self, other: &Location) -> i32 {
        return (self.x - other.x).abs() + (self.y - other.y).abs();
        // return (self.x - other.x).pow(2) + (self.y - other.y).pow(2).isqrt();
    }
}

impl From<(usize, usize)> for Location {
    fn from(values: (usize, usize)) -> Self {
        return Location {
            x: values.0 as i32,
            y: values.1 as i32,
        };
    }
}
