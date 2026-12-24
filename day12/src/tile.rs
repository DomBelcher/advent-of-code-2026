use std::fmt::{Debug, Display};

const WALL_CHAR: char = '#';
const EMPTY_CHAR: char = '.';

#[derive(PartialEq, Eq)]
pub enum Tile {
    Wall,
    Empty,
}

impl Tile {
    fn get_char(&self) -> char {
        return match self {
            Tile::Empty => EMPTY_CHAR,
            Tile::Wall => WALL_CHAR,
        };
    }
}

impl TryFrom<char> for Tile {
    type Error = ();
    fn try_from(value: char) -> Result<Self, Self::Error> {
        return match value {
            WALL_CHAR => Ok(Tile::Wall),
            EMPTY_CHAR => Ok(Tile::Empty),
            _ => Err(()),
        };
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "{}", self.get_char());
    }
}

impl Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return Display::fmt(self, f);
    }
}
