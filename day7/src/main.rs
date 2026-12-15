use std::{
    alloc::System,
    collections::{HashMap, HashSet},
    fs, println,
    time::{Instant, SystemTime, UNIX_EPOCH},
    vec,
};

mod coords;
mod duplicates;
mod instruction;

use coords::Coords;
use duplicates::Duplicates;
use instruction::{Instruction, Location};

const FILENAME: &str = "./input/input.txt";

fn main() {
    let instructions = parse_input(FILENAME);
    if instructions.is_err() {
        panic!("Parsing error");
    }
    let instructions = instructions.expect("is not error");
    println!("{} instructions", instructions.len());

    let instructions = dedup_instructions(&instructions);

    let graph = build_graph(&instructions);
    // for (loc, i) in graph.iter() {
    //     println!("{:?}", loc);
    //     println!("{:?}", i);
    // }

    let mut visited_locations = HashMap::new();
    let mut pending_coords = HashSet::new();

    let SHOVEL: Location = Location("SHOVEL".to_string());
    let target_coords = find_coords(&SHOVEL, &graph, &mut visited_locations, &mut pending_coords);
    println!("{:?}", target_coords);

    let QJWK = Location("QJWK".to_string());
    let target_coords = find_coords(&QJWK, &graph, &mut visited_locations, &mut pending_coords);
    println!("{:?}", target_coords);

    let X: Location = Location("X".to_string());
    let mut target_coords = None;
    // while target_coords.is_none() {
    pending_coords.clear();
    target_coords = find_coords(&X, &graph, &mut visited_locations, &mut pending_coords);

    println!("Unable to resolve {} locations", pending_coords.len());
    // }
    println!("{:?}", target_coords);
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
        Instruction::InlineWith(_, location_a, location_b) => inline_coords(
            find_coords(&location_a, graph, visited_locations, pending_coords),
            find_coords(&location_b, graph, visited_locations, pending_coords),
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
        if let Instruction::Relative(_, _, _) = instruct {
            instruct
                .invert_relative()
                .iter()
                .for_each(|invert_instruct| {
                    graph
                        .entry(invert_instruct.location())
                        .and_modify(|insts| insts.push(invert_instruct.clone()))
                        .or_insert(vec![invert_instruct.clone()]);
                });
            // graph
            //     .entry(location.clone())
            //     .and_modify(|insts| insts.push(instruct.clone()))
            //     .or_insert(vec![instruct.clone()]);
        }
        if let Instruction::Between(location, location_a, location_b) = instruct {
            // graph
            //     .entry(location.clone())
            //     .and_modify(|insts| insts.push(instruct.clone()))
            //     .or_insert(vec![instruct.clone()]);

            instruct.calc_inlines().iter().for_each(|inline_instruct| {
                graph
                    .entry(inline_instruct.location())
                    .and_modify(|insts| insts.push(inline_instruct.clone()))
                    .or_insert(vec![inline_instruct.clone()]);
            });
            // graph
            //     .entry(location_a.clone())
            //     .and_modify(|insts| insts.push(instruct.clone()))
            //     .or_insert(vec![instruct.clone()]);
        }
    }

    return graph;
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

fn inline_coords(c1: Option<Coords>, c2: Option<Coords>) -> Option<Coords> {
    if c1.is_none() || c2.is_none() {
        return None;
    }
    let diff = c2.as_ref().unwrap() - c1.as_ref().unwrap();
    return Some(c2.unwrap() + diff);
}

// fn add_to_graph(graph: &mut HashMap<Location, Vec<Instruction>>, instructions: &Instruction) {
//     graph
//         .entry(location.clone())
//         .and_modify(|insts| insts.push(instruct.clone()))
//         .or_insert(vec![inline_instruct.clone()]);
// }

fn dedup_instructions(instructions: &Vec<Instruction>) -> Vec<Instruction> {
    let mut duplicates = vec![];

    for i_idx in 0..instructions.len() {
        for j_idx in (i_idx + 1)..instructions.len() {
            if let Some(dups) = instructions[i_idx].is_duplicate(&instructions[j_idx]) {
                println!(
                    "Instruction {:?} is dupe of {:?}",
                    instructions[i_idx], instructions[j_idx]
                );
                println!("Duplicate locations: {:?} | {:?}", dups.0, dups.1);
                duplicates.push(dups);
            }
        }
    }
    println!("Duplicates:");
    println!("{:?}", duplicates);

    let mut new_instructions = instructions.clone();
    for duplicate in duplicates {
        for inst in new_instructions.iter_mut() {
            inst.replace_location(&duplicate.0, &duplicate.1);
        }
    }

    return new_instructions;
}
