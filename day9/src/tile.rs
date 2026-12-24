use std::fmt::Display;

use crate::{direction::Direction, trace::Trace};

const OBSTRUCTION: char = '#';
const DAMAGED: char = '.';
const HORIZONTAL: char = '-';
const VERTICAL: char = '|';

const CORNER_RD: char = 'F';
const CORNER_LD: char = '7';
const CORNER_RU: char = 'L';
const CORNER_LU: char = 'J';

#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub enum Tile {
    Obstruction,
    Damaged,
    Horizontal,
    Vertical,
    RightDown,
    LeftDown,
    RightUp,
    LeftUp,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Tile::Damaged => DAMAGED,
            Tile::Horizontal => HORIZONTAL,
            Tile::Vertical => VERTICAL,
            Tile::Obstruction => OBSTRUCTION,
            Tile::LeftDown => CORNER_LD,
            Tile::LeftUp => CORNER_LU,
            Tile::RightDown => CORNER_RD,
            Tile::RightUp => CORNER_RU,
        };
        write!(f, "{}", c)
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        return match value {
            OBSTRUCTION => Ok(Tile::Obstruction),
            DAMAGED => Ok(Tile::Damaged),
            HORIZONTAL => Ok(Tile::Horizontal),
            VERTICAL => Ok(Tile::Vertical),
            CORNER_LD => Ok(Tile::LeftDown),
            CORNER_LU => Ok(Tile::LeftUp),
            CORNER_RD => Ok(Tile::RightDown),
            CORNER_RU => Ok(Tile::RightUp),
            _ => Err(()),
        };
    }
}

impl Tile {
    pub fn tile_cost(&self) -> Option<i32> {
        return match self {
            Tile::Damaged => None,
            Tile::Obstruction => None,
            Tile::Vertical => Some(2),
            Tile::Horizontal => Some(3),
            Tile::RightDown => Some(5), // F
            Tile::LeftDown => Some(7),  // 7
            Tile::RightUp => Some(11),  // L
            Tile::LeftUp => Some(13),   // J
        };
    }

    #[allow(unused)]
    pub fn connections(&self) -> Option<Vec<Direction>> {
        return match self {
            Tile::Damaged => Some(vec![]),
            Tile::Obstruction => None,
            Tile::Vertical => Some(vec![Direction::Up, Direction::Down]),
            Tile::Horizontal => Some(vec![Direction::Left, Direction::Right]),
            Tile::RightDown => Some(vec![Direction::Right, Direction::Down]),
            Tile::LeftDown => Some(vec![Direction::Left, Direction::Down]),
            Tile::RightUp => Some(vec![Direction::Up, Direction::Right]),
            Tile::LeftUp => Some(vec![Direction::Down, Direction::Left]),
        };
    }
    // pub fn step(&self) -> Option<(i32, i32)> {
    //     return match self {
    //         Tile::Damaged => None,
    //         Tile::Horizontal => Some((0, 1)),
    //         Tile::Vertical => Some((1, 0)),
    //         Tile::Obstruction => None,
    //         Tile::LeftDown => (())
    //     };
    // }
}

impl From<&Trace> for Tile {
    fn from(trace: &Trace) -> Self {
        return match trace {
            Trace::Horizontal => Tile::Horizontal,
            Trace::Vertical => Tile::Vertical,
            Trace::RightDown => Tile::RightDown,
            Trace::LeftDown => Tile::LeftDown,
            Trace::RightUp => Tile::RightUp,
            Trace::LeftUp => Tile::LeftUp,
        };
    }
}
