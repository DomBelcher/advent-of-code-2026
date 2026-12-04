use std::{collections::HashMap, fs, println, time::Instant};

const FILENAME: &str = "./input/input.txt";

const N_WAYPOINTS: usize = 6;
const WAYPOINT_ORDER: [char; N_WAYPOINTS] = ['r', 'o', 'y', 'g', 'b', 'v'];
const START_WAYPOINT: char = 'r';

const PREFERENCE_ORDER: [char; N_WAYPOINTS] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn main() {
    let waypoints = parse_input(FILENAME);
    let p1_start_instant = Instant::now();

    let mut waypoint_mapping = HashMap::new();
    for (idx, waypoint) in WAYPOINT_ORDER.iter().enumerate() {
        waypoint_mapping.insert(*waypoint, idx);
    }

    let mut current_waypoint = &START_WAYPOINT;
    let mut current_waypoint_idx = *waypoint_mapping.get(current_waypoint).unwrap();

    let mut total_distance = 0;
    for next_waypoint in waypoints.iter() {
        let distance;
        let next_waypoint_idx;

        if current_waypoint == next_waypoint {
            distance = N_WAYPOINTS;
            next_waypoint_idx = current_waypoint_idx;
        } else {
            next_waypoint_idx = *waypoint_mapping.get(next_waypoint).unwrap();
            distance = (N_WAYPOINTS + next_waypoint_idx - current_waypoint_idx) % N_WAYPOINTS;
        }

        total_distance += distance;
        current_waypoint = next_waypoint;
        current_waypoint_idx = next_waypoint_idx;
    }
    println!("Total distance: {}", total_distance);
    println!(
        "Part 1 solved in {}μs",
        p1_start_instant.elapsed().as_micros()
    );

    let p2_start_instant = Instant::now();
    let mut total_optimal_distance = 0;

    let waypoint_counts = count_waypoints(&waypoints);
    let mut current_idx = 0;

    let mut preference_idx = current_idx;
    while current_idx < N_WAYPOINTS && preference_idx < N_WAYPOINTS {
        let current_waypoint = PREFERENCE_ORDER[current_idx];

        let preference = PREFERENCE_ORDER[preference_idx];

        let maybe_count = waypoint_counts.get(&preference);
        if maybe_count.is_some() {
            let distance = distance_between(current_waypoint, preference, &waypoint_mapping);
            let count = maybe_count.expect("must be some");

            total_optimal_distance += (count - 1) * N_WAYPOINTS + distance;

            current_idx = preference_idx;
            preference_idx = current_idx + 1;
        } else {
            preference_idx += 1;
        }
    }
    println!("Total optimal distance: {}", total_optimal_distance);
    println!(
        "Part 2 solved in {}μs",
        p2_start_instant.elapsed().as_micros()
    );
    println!("Total time: {}μs", p1_start_instant.elapsed().as_micros());
}

fn count_waypoints(waypoints: &Vec<char>) -> HashMap<char, usize> {
    let mut waypoint_counts = HashMap::new();
    waypoints.iter().for_each(|waypoint| {
        waypoint_counts
            .entry(*waypoint)
            .and_modify(|c| *c += 1)
            .or_insert(1);
    });
    return waypoint_counts;
}

fn distance_between(
    current_waypoint: char,
    next_waypoint: char,
    waypoint_mapping: &HashMap<char, usize>,
) -> usize {
    if current_waypoint == next_waypoint {
        return N_WAYPOINTS;
    }
    let current_waypoint_idx: &usize = waypoint_mapping.get(&current_waypoint).unwrap();
    let next_waypoint_idx: &usize = waypoint_mapping.get(&next_waypoint).unwrap();
    return (N_WAYPOINTS + next_waypoint_idx - current_waypoint_idx) % N_WAYPOINTS;
}

fn parse_input(filename: &str) -> Vec<char> {
    // const waypoint_mapping = WAYPOINT_ORDER.iter().enumerate().collect::<HashMap<_, _>>();

    return fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.chars())
        .flatten()
        .collect();
}
