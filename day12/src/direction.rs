use std::fmt::Display;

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
    pub fn get_door_loc(&self, room_size: usize) -> (usize, usize) {
        let door_loc = (room_size - 1) / 2;

        return match self {
            Direction::Up => (door_loc, 0),
            Direction::Down => (door_loc, room_size - 1),
            Direction::Left => (0, door_loc),
            Direction::Right => (room_size - 1, door_loc),
        };
    }

    pub fn get_edge_loc(&self, room_size: usize, index: usize) -> (usize, usize) {
        return match self {
            Direction::Up => (index, 0),
            Direction::Down => (index, room_size - 1),
            Direction::Left => (0, index),
            Direction::Right => (room_size - 1, index),
        };
    }
}

pub const ALL_DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Left,
    Direction::Down,
    Direction::Right,
];
