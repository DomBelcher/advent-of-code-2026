use std::collections::{HashMap, HashSet};

use crate::{
    direction::{self, ALL_DIRECTIONS, Direction},
    grid_location::GridLocation,
    path::{Path, PathTermini, PathTerminus},
    room::Room,
    tile::Tile,
};

const A_BIG_NUMBER: usize = usize::MAX / 2;

pub fn a_star_room_mundane(room: &Vec<Vec<Tile>>) -> Vec<Path> {
    let mut paths = HashMap::new();

    for start_dir in ALL_DIRECTIONS {
        for end_dir in ALL_DIRECTIONS {
            if start_dir == end_dir
                || paths.contains_key(&PathTermini::from((&start_dir, &end_dir)))
            {
                continue;
            }

            let path = a_star_mundane(start_dir.clone(), end_dir, room);
            if path.is_some() {
                let path = path.expect("Is some");
                paths.insert(path.termini(), path);
            }
        }
    }

    return paths.drain().map(|(_, v)| v).collect::<Vec<Path>>();
}

fn h(loc_a: (usize, usize), loc_b: (usize, usize)) -> usize {
    return loc_a.0.abs_diff(loc_b.0) + loc_a.1.abs_diff(loc_b.1);
}

fn a_star_mundane(start_dir: Direction, end_dir: Direction, room: &Vec<Vec<Tile>>) -> Option<Path> {
    let room_size = room.len();
    let start_loc = start_dir.get_door_loc(room_size);
    let end_loc = end_dir.get_door_loc(room_size);

    let mut open_set = HashSet::<(usize, usize)>::new();
    let mut g_scores = HashMap::<(usize, usize), usize>::new();
    let mut f_scores = HashMap::<(usize, usize), usize>::new();

    open_set.insert(start_loc);
    g_scores.insert(start_loc, 0);
    f_scores.insert(start_loc, h(start_loc, end_loc));

    while open_set.len() > 0 {
        let current = open_set
            .iter()
            .min_by_key(|loc| f_scores.get(loc).unwrap_or(&A_BIG_NUMBER))
            .expect("Open set has items")
            .clone();
        open_set.remove(&current);

        let current_g_score = *g_scores.get(&current)?;

        if current == end_loc {
            return Some(Path {
                in_location: start_dir,
                out_location: end_dir,
                steps: current_g_score,
            });
        }

        for direction in ALL_DIRECTIONS {
            let neighbour = move_in_direction(&current, &direction, room_size);
            if neighbour.is_none() {
                continue;
            }
            let neighbour = neighbour.expect("Is some");
            if room[neighbour.1][neighbour.0] == Tile::Wall {
                continue;
            }

            let tentative_g = current_g_score + 1;
            if &tentative_g < g_scores.get(&neighbour).unwrap_or(&A_BIG_NUMBER) {
                g_scores.insert(neighbour, tentative_g);
                f_scores.insert(neighbour, tentative_g + h(neighbour, end_loc));

                if !open_set.contains(&neighbour) {
                    open_set.insert(neighbour);
                }
            }
        }
    }

    return None;
}

fn find_recursive_paths(room: &Room, room_paths: &HashMap<char, Vec<Path>>) {
    for start_dir in ALL_DIRECTIONS {
        for start_idx in 0..room.size {
            for end_dir in ALL_DIRECTIONS {
                for end_idx in 0..room.size {
                    if start_dir == end_dir && start_idx == end_idx {
                        continue;
                    }
                    let start = GridLocation {
                        direction: start_dir.clone(),
                        grid_coords: vec![
                            (start_dir.get_edge_loc(room.size, start_idx)),
                            start_dir.get_door_loc(room.size),
                        ],
                    };
                    let end = GridLocation {
                        direction: end_dir.clone(),
                        grid_coords: vec![
                            (end_dir.get_edge_loc(room.size, end_idx)),
                            end_dir.get_door_loc(room.size),
                        ],
                    };
                    a_star_recursive(room, room_paths, start, end);
                }
            }
        }
    }
}

fn a_star_recursive(
    room: &Room,
    room_paths: &HashMap<char, Vec<Path>>,
    start: GridLocation,
    end: GridLocation,
) {
}

fn move_in_direction(
    coords: &(usize, usize),
    direction: &Direction,
    room_size: usize,
) -> Option<(usize, usize)> {
    match direction {
        Direction::Up => {
            if coords.1 == 0 {
                return None;
            }
            return Some((coords.0, coords.1 - 1));
        }
        Direction::Down => {
            if coords.1 == room_size - 1 {
                return None;
            }
            return Some((coords.0, coords.1 + 1));
        }
        Direction::Left => {
            if coords.0 == 0 {
                return None;
            }
            return Some((coords.0 - 1, coords.1));
        }
        Direction::Right => {
            if coords.0 == room_size - 1 {
                return None;
            }
            return Some((coords.0 + 1, coords.1));
        }
    };
}
