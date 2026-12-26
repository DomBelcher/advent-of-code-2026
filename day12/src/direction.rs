use std::fmt::Display;

use crate::coords::Coords;

#[derive(PartialEq, Eq, Clone, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Direction::Down => 'D',
                Direction::Left => 'L',
                Direction::Right => 'R',
                Direction::Up => 'U',
            }
        )
    }
}

impl Direction {
    pub fn others(&self) -> [Direction; 3] {
        return match self {
            Direction::Up => [Direction::Down, Direction::Left, Direction::Right],
            Direction::Down => [Direction::Up, Direction::Left, Direction::Right],
            Direction::Left => [Direction::Up, Direction::Down, Direction::Right],
            Direction::Right => [Direction::Up, Direction::Down, Direction::Left],
        };
    }

    pub fn get_door_loc(&self, room_size: i32) -> Coords {
        let last_room_idx = room_size - 1;
        let door_loc = last_room_idx / 2;

        return match self {
            Direction::Up => Coords::new(door_loc, 0),
            Direction::Down => Coords::new(door_loc, last_room_idx),
            Direction::Left => Coords::new(0, door_loc),
            Direction::Right => Coords::new(last_room_idx, door_loc),
        };
    }

    pub fn get_edge_loc(&self, room_size: i32, index: i32) -> Coords {
        let last_room_idx = room_size - 1;

        return match self {
            Direction::Up => Coords::new(0, index),
            Direction::Down => Coords::new(last_room_idx, index),
            Direction::Left => Coords::new(index, 0),
            Direction::Right => Coords::new(index, last_room_idx),
        };
    }

    pub fn opposite(&self) -> Direction {
        return match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        };
    }
}

pub const ALL_DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Left,
    Direction::Down,
    Direction::Right,
];
