use core::panic;
use std::{
    collections::{HashMap, HashSet},
    fs, println, vec,
};

mod constraint;
mod corner_candidates;
mod corner_utils;
mod light_utils;

use crate::{
    constraint::Constraint,
    corner_utils::{
        find_a_and_b, find_adjacent_corners, find_corner_coordinate_candidates, find_corners,
        find_opposing_corners, solve_corners,
    },
    light_utils::find_distance_between,
};
use corner_candidates::CornerCandidates;

const FILENAME: &str = "./input/input.txt";

const CONSTRAINTS: [Constraint; 3] = [
    Constraint {
        light_id: 1,
        coords: (47, 30),
    },
    Constraint {
        light_id: 2,
        coords: (29, 59),
    },
    Constraint {
        light_id: 3,
        coords: (56, 35),
    },
];
const TARGET_LIGHT: i32 = 2026;

fn main() {
    let listed_connections = parse_input(FILENAME);
    if listed_connections.is_err() {
        println!("Parsing error");
    }
    let listed_connections = listed_connections.expect("checked for error");

    let mut light_connections = HashMap::<i32, HashSet<i32>>::new();
    for (light_id, connections) in listed_connections.iter() {
        light_connections
            .entry(*light_id)
            .and_modify(|conns| conns.extend(connections.iter()))
            .or_insert(connections.clone().into_iter().collect());
        for connection_id in connections {
            light_connections
                .entry(*connection_id)
                .and_modify(|conns| {
                    conns.insert(*light_id);
                })
                .or_insert(HashSet::from([*light_id]));
        }
    }

    let corners = find_corners(&light_connections);
    println!("Corners: {:?}", corners);
    println!("# of lights: {}", light_connections.len());
    let side_len = light_connections.len().isqrt();

    let mut centre_candidates = light_connections
        .keys()
        .map(|k| *k)
        .collect::<HashSet<i32>>();
    for corner in corners {
        let possible_centres = find_lights_at_dist(corner, &light_connections, side_len);
        // println!(
        //     "Possible centres from corner {}: {:?}",
        //     corner, possible_centres
        // );
        centre_candidates = centre_candidates
            .intersection(&possible_centres)
            .map(|l| *l)
            .collect();
    }
    println!("candidates for centre: {:?}", centre_candidates);

    find_coordinates_for_light(TARGET_LIGHT, &light_connections, CONSTRAINTS);
}

// this does all work for the given input, but not totally for the example
// it could also probably be refactored to be a lot clearer
fn find_coordinates_for_light(
    light_id: i32,
    light_connections: &HashMap<i32, HashSet<i32>>,
    constraints: [Constraint; 3],
) -> Option<(i32, i32)> {
    let side_len_in_moves = light_connections.len().isqrt() - 1;

    let adjacent_corners = find_adjacent_corners(light_connections);
    let opposite_corners = find_opposing_corners(light_connections);
    let solved_corners = solve_corners(light_connections, &constraints.to_vec());

    println!("Opposite corners: {:?}", opposite_corners);
    println!("Solved corners: {:?}", solved_corners);
    let mut candidates_list = vec![];
    for (corner_id, adjacents) in adjacent_corners {
        let corner_coords = solved_corners
            .iter()
            .filter(|(c_idx, _)| *c_idx == corner_id)
            .next()
            .unwrap()
            .1;

        for adjacent_idx in adjacents {
            let mut light_candidates = CornerCandidates::new(light_id);

            let edge = (corner_id, adjacent_idx);
            let (a, b) = find_a_and_b(edge, light_id, light_connections, side_len_in_moves);

            light_candidates.x_candidates.insert(corner_coords.0 + a);
            light_candidates.x_candidates.insert(corner_coords.0 - a);
            light_candidates.x_candidates.insert(corner_coords.0 + b);
            light_candidates.x_candidates.insert(corner_coords.0 - b);
            light_candidates.y_candidates.insert(corner_coords.1 + a);
            light_candidates.y_candidates.insert(corner_coords.1 - a);
            light_candidates.y_candidates.insert(corner_coords.1 + b);
            light_candidates.y_candidates.insert(corner_coords.1 - b);

            candidates_list.push(light_candidates);
        }

        // let distance_to_light = find_distance_between(light_id, corner_id, light_connections);
        // println!(
        //     "Corner {} {:?} is {} from target light {}",
        //     corner_id, corner_coords, distance_to_light, light_id
        // );
    }

    let light_coords = CornerCandidates::solve(&candidates_list);
    println!("{:?}", light_coords);

    return light_coords;
}

fn find_lights_at_dist(
    light_id: i32,
    light_connections: &HashMap<i32, HashSet<i32>>,
    distance: usize,
) -> HashSet<i32> {
    let mut visited = HashSet::new();
    let mut open = HashSet::from([light_id]);

    for _ in 0..distance - 1 {
        let mut new_open = HashSet::new();
        for current in open {
            visited.insert(current);
            new_open.extend(
                light_connections
                    .get(&current)
                    .expect("Should have connections")
                    .iter()
                    .map(|id| *id)
                    .filter(|id| !visited.contains(id)),
            );
        }
        open = new_open;
    }
    return open;

    // return HashSet::new();
}

fn parse_input(filename: &str) -> Result<Vec<(i32, Vec<i32>)>, ()> {
    return fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| {
            let parts = line.split('-').collect::<Vec<_>>();
            let light_id = i32::from_str_radix(parts[0], 10);
            if light_id.is_err() {
                return Err(());
            }
            let connected_lights = parts[1]
                .split(',')
                .map(|id_str| i32::from_str_radix(id_str, 10))
                .map(|parse_result| parse_result.map_err(|_| ()))
                .collect::<Result<Vec<i32>, ()>>();
            if connected_lights.is_err() {
                return Err(());
            }

            return Ok((
                light_id.expect("checked for error"),
                connected_lights.expect("checked for error"),
            ));
        })
        .collect();
}
