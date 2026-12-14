use std::collections::{HashMap, HashSet};

use crate::tile::Tile;

pub fn a_star_room_mundane(room: Vec<Vec<Tile>>) -> Vec<Path> {
    let room_size = room.len();

    for start_dir in [Direction::Up, Direction::Left, Direction::Down] {
        for end_dir in [
            Direction::Up,
            Direction::Left,
            Direction::Down,
            Direction::Right,
        ] {
            if start_dir == end_dir {
                continue;
            }

            let start_loc = start_dir.get_door_loc(room_size);
            let end_loc = end_dir.get_door_loc(room_size);

            let mut open_set = HashSet::<(usize, usize)>::new();
            let mut g_scores = HashMap::<(usize, usize), usize>::new();
            let mut f_scores = HashMap::<(usize, usize), usize>::new();

            open_set.insert(start_loc);
            g_scores.insert(start_loc, 0);
            f_scores.insert(start_loc, h(start_loc, end_loc));

            while open_set.len() > 0 {
                // TODO implement A* algorithm
            }
        }
    }

    return vec![];
}

fn h(loc_a: (usize, usize), loc_b: (usize, usize)) -> usize {
    return loc_a.0.abs_diff(loc_b.0) + loc_a.1.abs_diff(loc_b.1);
}

#[derive(PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn get_door_loc(&self, room_size: usize) -> (usize, usize) {
        let door_loc = (room_size - 1) / 2;

        return match self {
            Direction::Up => (door_loc, 0),
            Direction::Down => (door_loc, room_size - 1),
            Direction::Left => (0, door_loc),
            Direction::Right => (room_size - 1, door_loc),
        };
    }
}

pub struct Path {
    in_location: Direction,
    out_location: Direction,
    steps: usize,
}
