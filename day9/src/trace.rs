use std::collections::HashSet;

use crate::{
    direction::{self, Direction},
    tile::Tile,
};

#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub enum Trace {
    Horizontal,
    Vertical,
    RightDown,
    LeftDown,
    RightUp,
    LeftUp,
}

impl Trace {
    const ALL: [Trace; 6] = [
        Trace::Horizontal,
        Trace::Vertical,
        Trace::RightDown,
        Trace::LeftDown,
        Trace::RightUp,
        Trace::LeftUp,
    ];

    pub fn all() -> HashSet<Trace> {
        return Trace::ALL
            .iter()
            .map(|v| v.clone())
            .collect::<HashSet<Trace>>();
    }

    pub fn connects_to(&self, direction: &Direction) -> bool {
        return match self {
            Trace::Vertical => match direction {
                Direction::Down => true,
                Direction::Up => true,
                _ => false,
            },
            Trace::Horizontal => match direction {
                Direction::Left => true,
                Direction::Right => true,
                _ => false,
            },
            Trace::RightDown => match direction {
                Direction::Right => true,
                Direction::Down => true,
                _ => false,
            },
            Trace::LeftDown => match direction {
                Direction::Left => true,
                Direction::Down => true,
                _ => false,
            },
            Trace::RightUp => match direction {
                Direction::Right => true,
                Direction::Up => true,
                _ => false,
            },
            Trace::LeftUp => match direction {
                Direction::Left => true,
                Direction::Up => true,
                _ => false,
            },
        };
    }

    pub fn connects_from(&self, direction: &Direction) -> bool {
        return match self {
            Trace::Vertical => match direction {
                Direction::Down => true,
                Direction::Up => true,
                _ => false,
            },
            Trace::Horizontal => match direction {
                Direction::Left => true,
                Direction::Right => true,
                _ => false,
            },
            Trace::RightDown => match direction {
                Direction::Left => true,
                Direction::Up => true,
                _ => false,
            },
            Trace::LeftDown => match direction {
                Direction::Right => true,
                Direction::Up => true,
                _ => false,
            },
            Trace::RightUp => match direction {
                Direction::Left => true,
                Direction::Down => true,
                _ => false,
            },
            Trace::LeftUp => match direction {
                Direction::Right => true,
                Direction::Down => true,
                _ => false,
            },
        };
    }

    pub fn connections(&self) -> Vec<Direction> {
        return match self {
            Trace::Vertical => vec![Direction::Up, Direction::Down],
            Trace::Horizontal => vec![Direction::Left, Direction::Right],
            Trace::RightDown => vec![Direction::Right, Direction::Down],
            Trace::LeftDown => vec![Direction::Left, Direction::Down],
            Trace::RightUp => vec![Direction::Up, Direction::Right],
            Trace::LeftUp => vec![Direction::Down, Direction::Left],
        };
    }

    pub fn impossible_connections(&self) -> Vec<Direction> {
        return match self {
            Trace::Vertical => vec![Direction::Left, Direction::Right],
            Trace::Horizontal => vec![Direction::Up, Direction::Down],
            Trace::RightDown => vec![Direction::Left, Direction::Up],
            Trace::LeftDown => vec![Direction::Right, Direction::Up],
            Trace::RightUp => vec![Direction::Down, Direction::Left],
            Trace::LeftUp => vec![Direction::Down, Direction::Right],
        };
    }

    pub fn possible_traces_for(incoming_direction: &Direction) -> [Trace; 3] {
        return match incoming_direction {
            Direction::Up => [Trace::Vertical, Trace::LeftDown, Trace::RightDown],
            Direction::Down => [Trace::Vertical, Trace::LeftUp, Trace::RightUp],
            Direction::Left => [Trace::Horizontal, Trace::RightDown, Trace::RightUp],
            Direction::Right => [Trace::Horizontal, Trace::LeftDown, Trace::LeftUp],
        };
    }

    // impossible traces for incoming direction
    pub fn impossible_traces_for(incoming_direction: &Direction) -> [Trace; 3] {
        return match incoming_direction {
            Direction::Up => [Trace::Horizontal, Trace::LeftUp, Trace::RightUp],
            Direction::Down => [Trace::Horizontal, Trace::LeftDown, Trace::RightDown],
            Direction::Left => [Trace::Vertical, Trace::LeftDown, Trace::LeftUp],
            Direction::Right => [Trace::Vertical, Trace::RightDown, Trace::RightUp],
        };
    }
}

impl TryFrom<&Tile> for Trace {
    type Error = ();

    fn try_from(tile: &Tile) -> Result<Self, Self::Error> {
        return match tile {
            Tile::Obstruction => Err(()),
            Tile::Damaged => Err(()),
            Tile::Horizontal => Ok(Trace::Horizontal),
            Tile::Vertical => Ok(Trace::Vertical),
            Tile::RightDown => Ok(Trace::RightDown),
            Tile::LeftDown => Ok(Trace::LeftDown),
            Tile::RightUp => Ok(Trace::RightUp),
            Tile::LeftUp => Ok(Trace::LeftUp),
        };
    }
}

impl TryFrom<&Option<&Tile>> for Trace {
    type Error = ();

    fn try_from(tile: &Option<&Tile>) -> Result<Self, Self::Error> {
        if tile.is_none() {
            return Err(());
        }

        return match tile.expect("Is some") {
            Tile::Obstruction => Err(()),
            Tile::Damaged => Err(()),
            Tile::Horizontal => Ok(Trace::Horizontal),
            Tile::Vertical => Ok(Trace::Vertical),
            Tile::RightDown => Ok(Trace::RightDown),
            Tile::LeftDown => Ok(Trace::LeftDown),
            Tile::RightUp => Ok(Trace::RightUp),
            Tile::LeftUp => Ok(Trace::LeftUp),
        };
    }
}
