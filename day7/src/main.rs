use std::{
    collections::{HashMap, HashSet},
    fs, println, vec,
};

mod coords;
mod duplicates;
mod instruction;
mod instruction_matrix;
mod linalg;
mod location;

use coords::Coords;
use duplicates::Duplicates;
use instruction::Instruction;
use location::Location;

use crate::{instruction::permute_instructions, linalg::linear_equation};

const FILENAME: &str = "./input/input.txt";

fn main() {
    let instructions = parse_input(FILENAME).expect("Should parse correctly");
    // let mut instructions = permute_instructions(&instructions);

    println!("{} instructions", instructions.len());

    let mut X = Location("X".to_string());

    // count_locations(&instructions);

    // loop {
    // let duplicate_locations = duplicates::calculate_duplicates(&instructions);
    //     println!("There are {} duplicated keys", duplicate_locations.len());
    //     println!(
    //         "There are {} duplicated locations",
    //         duplicate_locations.size()
    //     );
    //     if duplicate_locations.len() == 0 {
    //         break;
    //     }
    //     println!(
    //         "Duplicate uniqueness holds: {}",
    //         duplicate_locations.verify_uniquenes()
    //     );
    //     let x_dedup = duplicate_locations.find_replacement_key(&X);
    //     if x_dedup.is_some() {
    //         X = x_dedup.expect("is some");
    //         println!("X deduped to {:?}", X);
    //     }
    // let instructions = dedup_instructions(&instructions, &duplicate_locations);
    //     count_locations(&instructions);
    // }
    // let instructions = instructions;
    // println!(
    //     "total locations after dedup: {}",
    //     instructions
    //         .iter()
    //         .fold(HashSet::new(), |mut set, inst| {
    //             inst.locations().into_iter().for_each(|loc| {
    //                 set.insert(loc);
    //             });
    //             return set;
    //         })
    //         .len()
    // );

    // let duplicate_locations = duplicates::calculate_duplicates(&instructions);
    // println!("There are {} duplicated keys", duplicate_locations.len());

    let graph = build_graph(&instructions);
    // for (loc, i) in graph.iter() {
    //     println!("{:?}", loc);
    //     println!("{:?}", i);
    // }

    let mut visited_locations = HashMap::new();
    let mut pending_coords = HashSet::new();

    let SHOVEL: Location = Location("SHOVEL".to_string());
    let target_coords = find_coords(&SHOVEL, &graph, &mut visited_locations, &mut pending_coords);
    println!("{:?}: {:?}", SHOVEL, target_coords);

    let x_instructions = find_instructions_for(&X, &graph, &mut HashSet::new())
        .iter()
        .collect::<Vec<_>>();

    let ([mut x_system, mut y_system], location_mapping) =
        instruction_matrix::build_matrix(&instructions);

    let shovel_idx = location_mapping.get(&SHOVEL).expect("Should have mapping");
    let x_idx = location_mapping.get(&X).expect("Should have mapping");

    println!("Shovel idx: {}", shovel_idx);
    println!("X idx: {}", x_idx);

    linear_equation::reduce_matrix(&mut x_system.matrix, &mut x_system.values);
    linear_equation::reduce_matrix(&mut y_system.matrix, &mut y_system.values);

    println!(
        "non-zero entries in shovel column: {}",
        x_system
            .matrix
            .iter()
            .filter(|row| row[shovel_idx] != 0)
            .count()
    );
    println!(
        "non-zero entries in X column: {}",
        x_system.matrix.iter().filter(|row| row[x_idx] != 0).count()
    );
    let shovel_row_idx = x_system
        .matrix
        .iter()
        .enumerate()
        .map(|(row_idx, row)| (row_idx, row[shovel_idx]))
        .filter(|(_, v)| *v != 0)
        .next()
        .expect("should exist")
        .0;
    let x_row_idx = x_system
        .matrix
        .iter()
        .enumerate()
        .map(|(row_idx, row)| (row_idx, row[x_idx]))
        .filter(|(_, v)| *v != 0)
        .next()
        .expect("should exist")
        .0;
    println!(
        "shovel var: {}",
        x_system.matrix[shovel_idx][shovel_row_idx]
    );
    println!(
        "non-zero entries in shovel row: {}",
        x_system.matrix[shovel_row_idx]
            .iter()
            .filter(|v| **v != 0)
            .count()
    );
    println!("shovel solution?: {}", x_system.values[shovel_row_idx]);
    println!("shovel solution?: {}", y_system.values[shovel_row_idx]);
    println!("x solution?: {}", x_system.values[x_row_idx]);
    println!("x solution?: {}", y_system.values[x_row_idx]);
    // let solution = linalg::linalg::solve(&x_system.matrix, &x_system.values);

    // println!("Shovel: {}", solution[shovel_idx]);
    // println!("X: {}", solution[x_idx])
    // let QJWK = Location("QJWK".to_string());
    // let target_coords = find_coords(&X, &graph, &mut visited_locations, &mut pending_coords);
    // println!("{:?}: {:?}", X, target_coords);

    // let X: Location = duplicate_locations
    //     .find_replacement_key(&Location("X".to_string()))
    //     .expect("Should return either X or a duplicate");
    // let mut target_coords = None;
    // let mut last = 1;
    // while target_coords.is_none() && pending_coords.len() != last {
    //     last = pending_coords.len();
    //     pending_coords.clear();
    //     target_coords = find_coords(&X, &graph, &mut visited_locations, &mut pending_coords);
    //     println!("{:?}: {:?}", X, target_coords);

    //     println!("Unable to resolve {} locations", pending_coords.len());
    // }
    // println!("Unable to resolve the following coords:");
    // println!("{:?}", pending_coords);
    // println!("{:?}", target_coords);
}

fn find_coords(
    target: &Location,
    graph: &HashMap<Location, Vec<Instruction>>,
    visited_locations: &mut HashMap<Location, Coords>,
    pending_coords: &mut HashSet<Location>,
) -> Option<Coords> {
    if visited_locations.contains_key(target) {
        return visited_locations.get(target).map(|c| c.clone());
    }
    if pending_coords.contains(target) {
        return None;
    }
    pending_coords.insert(target.clone());

    let target_instructions = graph.get(&target);
    if target_instructions.is_none() {
        println!("no instructions for target location {:?}", target);
        return None;
    }
    let target_instructions = target_instructions.expect("is some");
    if target_instructions.len() != 1 {
        // println!("too many instructions for target location {:?}", target);
        // return None;
    }
    // let not_pending = target_instructions
    //     .iter()
    //     .filter(|i| !pending_coords.contains(&i.location()));
    // let id = (SystemTime::now()
    //     .duration_since(UNIX_EPOCH)
    //     .unwrap()
    //     .as_millis() as usize)
    //     % target_instructions.len();

    let mut coords = None;
    for idx in 0..target_instructions.len() {
        coords = resolve_instruction(
            &target_instructions[idx],
            graph,
            visited_locations,
            pending_coords,
        );
        if coords.is_some() {
            break;
        }
    }

    if coords.is_some() {
        visited_locations.insert(target.clone(), coords.clone().unwrap());
    }

    return coords;
}

fn resolve_instruction(
    instruction: &Instruction,
    graph: &HashMap<Location, Vec<Instruction>>,
    visited_locations: &mut HashMap<Location, Coords>,
    pending_coords: &mut HashSet<Location>,
) -> Option<Coords> {
    return match instruction {
        Instruction::Absolute(_, coords) => Some(coords.clone()),
        Instruction::Relative(_, relative_coords, source_loc) => add_coords(
            find_coords(&source_loc, graph, visited_locations, pending_coords),
            Some(relative_coords.clone()),
        ),
        Instruction::Between(_, location_a, location_b) => between_coords(
            find_coords(&location_a, graph, visited_locations, pending_coords),
            find_coords(&location_b, graph, visited_locations, pending_coords),
        ),
        Instruction::InlineWith(_, centre_loc, end_loc) => inline_coords(
            find_coords(&centre_loc, graph, visited_locations, pending_coords),
            find_coords(&end_loc, graph, visited_locations, pending_coords),
        ),
    };
}

fn build_graph(instructions: &Vec<Instruction>) -> HashMap<Location, Vec<Instruction>> {
    let mut graph = HashMap::<Location, Vec<Instruction>>::new();

    for instruct in instructions {
        graph
            .entry(instruct.location())
            .and_modify(|insts| insts.push(instruct.clone()))
            .or_insert(vec![instruct.clone()]);

        // if let Instruction::Absolute(location, _) = instruct {
        //     graph
        //         .entry(location.clone())
        //         .and_modify(|insts| insts.push(instruct.clone()))
        //         .or_insert(vec![instruct.clone()]);
        // }
        // if let Instruction::Relative(_, _, _) = instruct {
        //     instruct
        //         .invert_relative()
        //         .iter()
        //         .for_each(|invert_instruct| {
        //             graph
        //                 .entry(invert_instruct.location())
        //                 .and_modify(|insts| insts.push(invert_instruct.clone()))
        //                 .or_insert(vec![invert_instruct.clone()]);
        //         });
        //     // graph
        //     //     .entry(location.clone())
        //     //     .and_modify(|insts| insts.push(instruct.clone()))
        //     //     .or_insert(vec![instruct.clone()]);
        // }
        // if let Instruction::Between(_, _, _) = instruct {
        //     // graph
        //     //     .entry(location.clone())
        //     //     .and_modify(|insts| insts.push(instruct.clone()))
        //     //     .or_insert(vec![instruct.clone()]);

        //     instruct.calc_inlines().iter().for_each(|inline_instruct| {
        //         graph
        //             .entry(inline_instruct.location())
        //             .and_modify(|insts| insts.push(inline_instruct.clone()))
        //             .or_insert(vec![inline_instruct.clone()]);
        //     });
        //     // graph
        //     //     .entry(location_a.clone())
        //     //     .and_modify(|insts| insts.push(instruct.clone()))
        //     //     .or_insert(vec![instruct.clone()]);
        // }
    }

    return graph;
}

fn find_instructions_for(
    location: &Location,
    graph: &HashMap<Location, Vec<Instruction>>,
    visited_locations: &mut HashSet<Location>,
) -> HashSet<Instruction> {
    let mut instructions = HashSet::new();

    if visited_locations.contains(location) {
        return instructions;
    }

    visited_locations.insert(location.clone());

    graph
        .get(location)
        .unwrap_or(&vec![])
        .iter()
        .for_each(|instruction| {
            instructions.insert(instruction.clone());
            instruction.locations().iter().for_each(|loc| {
                let loc_instructions = find_instructions_for(loc, graph, visited_locations);
                loc_instructions.into_iter().for_each(|loc_instruction| {
                    instructions.insert(loc_instruction);
                });
            });
        });

    return instructions;
}

fn parse_input(filename: &str) -> Result<Vec<Instruction>, ()> {
    return fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| Instruction::try_from(line))
        .collect();
}

fn add_coords(c1: Option<Coords>, c2: Option<Coords>) -> Option<Coords> {
    if c1.is_none() || c2.is_none() {
        return None;
    }
    return Some(c1.unwrap() + c2.unwrap());
}

fn between_coords(c1: Option<Coords>, c2: Option<Coords>) -> Option<Coords> {
    if c1.is_none() || c2.is_none() {
        return None;
    }
    return Some((c1.unwrap() + c2.unwrap()) / 2);
}

fn inline_coords(centre_coords: Option<Coords>, end_coords: Option<Coords>) -> Option<Coords> {
    if centre_coords.is_none() || end_coords.is_none() {
        return None;
    }
    let diff = end_coords.as_ref().unwrap() - centre_coords.as_ref().unwrap();
    return Some(centre_coords.unwrap() - diff);
}

// fn add_to_graph(graph: &mut HashMap<Location, Vec<Instruction>>, instructions: &Instruction) {
//     graph
//         .entry(location.clone())
//         .and_modify(|insts| insts.push(instruct.clone()))
//         .or_insert(vec![inline_instruct.clone()]);
// }

fn dedup_instructions(
    instructions: &Vec<Instruction>,
    duplicates: &Duplicates,
) -> Vec<Instruction> {
    // println!("Duplicates:");
    // println!("{:?}", duplicates.get());

    let mut new_instructions = instructions.clone();
    for (key, duplicate_keys) in duplicates.get_mapping().iter() {
        for key_to_replace in duplicate_keys.iter() {
            for inst in new_instructions.iter_mut() {
                inst.replace_location(key_to_replace, key);
            }
        }
    }

    return new_instructions;
}

fn count_locations(instructions: &Vec<Instruction>) -> usize {
    let n_instructions = instructions
        .iter()
        .fold(HashSet::new(), |mut set, inst| {
            inst.locations().into_iter().for_each(|loc| {
                set.insert(loc);
            });
            return set;
        })
        .len();
    println!("total locations: {}", n_instructions);
    return n_instructions;
}
