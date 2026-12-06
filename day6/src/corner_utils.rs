use std::{
    collections::{HashMap, HashSet},
    vec,
};

use crate::{
    Constraint,
    constraint::{self, remove_duplicates},
    corner_candidates::CornerCandidates,
    find_lights_at_dist,
    light_utils::find_distance_between,
};

pub fn find_opposing_corners(light_connections: &HashMap<i32, HashSet<i32>>) -> [(i32, i32); 2] {
    let corners = find_corners(light_connections);
    if corners.len() != 4 {
        panic!("not enough corners");
    }

    let corner1_id = corners[0];
    let side_len = light_connections.len().isqrt();
    let lights_n_away = find_lights_at_dist(corner1_id, light_connections, side_len);

    let corner_pair_1 = corners
        .iter()
        .filter(|c| lights_n_away.contains(c))
        .map(|i| *i)
        .collect::<Vec<i32>>();
    let corner_pair_2 = corners
        .iter()
        .filter(|c| !lights_n_away.contains(c))
        .map(|i| *i)
        .collect::<Vec<i32>>();

    if corner_pair_1.len() != 2 || corner_pair_2.len() != 2 {
        panic!("No corner pairs");
    }

    return [
        (corner_pair_1[0], corner_pair_1[1]),
        (corner_pair_2[0], corner_pair_2[1]),
    ];
}

pub fn find_corners(light_connections: &HashMap<i32, HashSet<i32>>) -> Vec<i32> {
    let mut corners = vec![];
    for (light_id, connections) in light_connections.iter() {
        if connections.len() == 2 {
            corners.push(*light_id);
        }
    }
    return corners;
}

pub fn find_adjacent_corners(
    light_connections: &HashMap<i32, HashSet<i32>>,
) -> [(i32, [i32; 2]); 4] {
    let corners = find_corners(light_connections);
    if corners.len() != 4 {
        panic!("not enough corners");
    }
    let side_len = light_connections.len().isqrt();

    let mut adjacent_corners = [(0, [0, 0]), (0, [0, 0]), (0, [0, 0]), (0, [0, 0])];
    for (corner_idx, corner) in corners.iter().enumerate() {
        adjacent_corners[corner_idx].0 = *corner;

        let lights_n_away = find_lights_at_dist(*corner, light_connections, side_len);
        let corner_pair = corners
            .iter()
            .filter(|c| lights_n_away.contains(c))
            .map(|i| *i)
            .collect::<Vec<i32>>();

        if corner_pair.len() != 2 {
            panic!("Unable to construct corner pair for corner {}", corner_idx);
        }

        adjacent_corners[corner_idx].1 = [corner_pair[0], corner_pair[1]];
    }

    return adjacent_corners;
}

pub fn find_corner_coordinate_candidates(
    corner_idx: i32,
    adjacent_idx: i32,
    constraints: &Vec<Constraint>,
    side_len_in_moves: usize,
    light_connections: &HashMap<i32, HashSet<i32>>,
) -> Vec<CornerCandidates> {
    let mut corner_candidates = vec![];
    for constraint in constraints {
        let mut candidates = CornerCandidates::new(corner_idx);

        // println!("Constraint:");
        // println!("{:?}", constraint);
        let edge = (corner_idx, adjacent_idx);

        let (a, b) = find_a_and_b(
            edge,
            constraint.light_id,
            light_connections,
            side_len_in_moves,
        );
        // let distances = (
        //     find_distance_between(edge.0, constraint.light_id, light_connections),
        //     find_distance_between(edge.1, constraint.light_id, light_connections),
        // );
        // let sum = (distances.0 + distances.1) as i32;

        // // println!("distances: {:?}", distances);
        // // println!("sum: {}", sum);

        // let a;
        // let b;
        // // if distances.0 == distances.1 {
        // //     a = 0;
        // //     b = distances.0 as i32;
        // // } else
        // if distances.0 == 0 {
        //     a = 0;
        //     b = 0;
        // } else {
        //     a = (sum - side_len_in_moves as i32) / 2;
        //     b = distances.0 as i32 - a;
        // }
        // println!("a: {} | b: {}", a, b);

        candidates.x_candidates.insert(constraint.coords.0 + a);
        candidates.x_candidates.insert(constraint.coords.0 - a);
        candidates.x_candidates.insert(constraint.coords.0 + b);
        candidates.x_candidates.insert(constraint.coords.0 - b);
        candidates.y_candidates.insert(constraint.coords.1 + a);
        candidates.y_candidates.insert(constraint.coords.1 - a);
        candidates.y_candidates.insert(constraint.coords.1 + b);
        candidates.y_candidates.insert(constraint.coords.1 - b);

        corner_candidates.push(candidates);
    }
    return corner_candidates;
}

pub fn solve_corners(
    light_connections: &HashMap<i32, HashSet<i32>>,
    constraints: &Vec<Constraint>,
) -> Vec<(i32, (i32, i32))> {
    let side_len_in_moves = light_connections.len().isqrt() - 1;
    println!("Side length: {}", side_len_in_moves);

    let opposing_corners = find_opposing_corners(&light_connections);
    println!("Opposing corners: {:?}", opposing_corners);

    let adjacent_corners = find_adjacent_corners(light_connections);
    println!("Adjcanent corners: {:?}", adjacent_corners);

    let mut solved_corners = vec![];
    let mut new_constraints = vec![];
    let mut unsolved_count = 0;

    for (corner_idx, adjacents) in adjacent_corners {
        let mut candidates = vec![];

        for adjacent_idx in adjacents {
            candidates.append(&mut find_corner_coordinate_candidates(
                corner_idx,
                adjacent_idx,
                &constraints,
                side_len_in_moves,
                light_connections,
            ));
        }

        println!("attempting to solve corner {}", corner_idx);
        println!("Using candidates:");
        println!("{:?}", candidates);
        let possible_coords = CornerCandidates::solve(&candidates);
        println!("Coordinates for corner {}:", corner_idx);
        println!("{:?}", possible_coords);
        if possible_coords.is_some() {
            solved_corners.push((corner_idx, possible_coords.unwrap()));
            new_constraints.push(Constraint {
                light_id: corner_idx,
                coords: possible_coords.unwrap(),
            })
        } else {
            unsolved_count += 1;
        }
    }

    if unsolved_count == 0 {
        return solved_corners;
    }

    let mut all_constraints = constraints.clone().into_iter().collect::<Vec<Constraint>>();
    all_constraints.append(&mut new_constraints.into_iter().collect());
    // all_constraints.dedup();
    return solve_corners(light_connections, &remove_duplicates(&all_constraints));
}

pub fn find_a_and_b(
    edge: (i32, i32),
    light_id: i32,
    light_connections: &HashMap<i32, HashSet<i32>>,
    side_len_in_moves: usize,
) -> (i32, i32) {
    let distances = (
        find_distance_between(edge.0, light_id, light_connections),
        find_distance_between(edge.1, light_id, light_connections),
    );
    let sum = (distances.0 + distances.1) as i32;

    let a;
    let b;

    if distances.0 == 0 {
        a = 0;
        b = 0;
    } else {
        a = (sum - side_len_in_moves as i32) / 2;
        b = distances.0 as i32 - a;
    }
    return (a, b);
}
