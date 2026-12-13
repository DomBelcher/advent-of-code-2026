use std::fs;

mod heuristics;
mod instruction;
mod location;
mod region;
mod region_builder;
mod tile;

use region::Region;

use crate::region_builder::RegionBuilder;

const FILENAME: &str = "./input/input.txt";

fn main() {
    let regions = parse_input(FILENAME).expect("Parsing error");
    println!("There are {} regions", regions.len());

    let mut total: i64 = 1;
    for (idx, region) in regions.iter().enumerate() {
        let mut region_total = 0;
        println!("Region {}", idx);
        for robot_start in region.robot_locations.iter() {
            let connected_shelters = region.find_connected_shelters(robot_start);
            println!(
                "Robot at location {} is connected to shelters at {:?}",
                robot_start, connected_shelters
            );
            for shelter in connected_shelters.iter() {
                let distance = region.a_star(robot_start, shelter);
                println!(
                    "Distance from robot {} to shelter {}: {:?}",
                    robot_start, shelter, distance
                );
                if distance.is_some() {
                    region_total += distance.unwrap();
                }
            }
        }
        total *= region_total as i64;
    }

    println!("Total number of moves: {}", total);

    let mut total = 1;
    for (idx, region) in regions.iter().enumerate() {
        println!("Region {}", idx);
        let n_instructions = region.broadcast_a_star();
        println!("region total: {:?}", n_instructions);
        if n_instructions.is_some() {
            total *= n_instructions.unwrap();
        }
    }
    println!("Total number of moves: {}", total);
}

fn parse_input(filename: &str) -> Result<Vec<Region>, ()> {
    // return Mainboard::try_from(
    return RegionBuilder::from(fs::read_to_string(filename).unwrap().lines().into_iter()).build();
}
