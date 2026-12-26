mod a_star;
mod coords;
mod dijkstra;
mod direction;
mod grid_location;
mod path;
mod recursive_solver;
mod room;
mod room_mode;
mod tile;
mod warehouse_coords;

use std::{collections::HashMap, fs};

use room::Room;

use crate::{
    dijkstra::{dijkstra_room_mundane, dijkstra_room_recursive},
    path::{Path, PathTerminus},
    recursive_solver::find_entrypoints_for,
};

// use crate::a_star::a_star_room_mundane;

const FILENAME: &str = "./input/input.txt";

const WORKSHOP_ROOM: char = 'T';
const N_RECURSIVE_DEPLOYMENTS: usize = 9;

fn main() {
    let rooms = parse_input(FILENAME).expect("Should parse correctly");
    println!("There are {} rooms", rooms.len());

    let mut room_paths: HashMap<char, HashMap<PathTerminus, Vec<Path>>> = HashMap::new();

    for room in rooms.values() {
        println!("Room {} | mundane mode", room.room_id);
        let mundane_paths = dijkstra_room_mundane(&room);
        // terminus_paths.insert(, mundane_paths);

        println!("{:?}", mundane_paths.len());
        room_paths.insert(room.room_id, mundane_paths);
    }
    println!("{:?}", room_paths);

    // find_entrypoints_for(
    //     WORKSHOP_ROOM,
    //     &rooms,
    //     N_RECURSIVE_DEPLOYMENTS,
    //     &room_paths,
    //     &direction::Direction::Left,
    // );

    let mut prev_room_paths = room_paths;

    for recursion_depth in 1..N_RECURSIVE_DEPLOYMENTS {
        let mut recursive_room_paths = HashMap::new();

        for room in rooms.values() {
            // if room.room_id != WORKSHOP_ROOM {
            //     continue;
            // }

            println!(
                "Room {} | recursive mode :: depth {}",
                room.room_id, recursion_depth
            );
            let recursive_paths = dijkstra_room_recursive(&room, recursion_depth, &prev_room_paths);
            println!("# of paths: {}", recursive_paths.len());
            recursive_room_paths.insert(room.room_id, recursive_paths);
        }
        prev_room_paths = recursive_room_paths;
        // println!("{}", prev_room_paths.len());
    }

    for room in rooms.values() {
        if room.room_id != WORKSHOP_ROOM {
            continue;
        }

        println!("Room {} | recursive mode", room.room_id);
        let recursive_paths =
            dijkstra_room_recursive(&room, N_RECURSIVE_DEPLOYMENTS, &prev_room_paths);
        println!(
            "{:?}",
            recursive_paths.iter().filter(|(_, paths)| paths.len() > 0)
        );
        // recursive_room_paths.insert(room.room_id, recursive_paths);
    }
}

fn parse_input(filename: &str) -> Result<HashMap<char, Room>, ()> {
    let mut rooms = HashMap::new();

    let mut room_data = vec![];
    let file_data = fs::read_to_string(filename).map_err(|_| ())?;
    for line in file_data.lines() {
        if line.starts_with("Room ") && room_data.len() > 0 {
            let room = Room::try_from(&room_data)?;
            rooms.insert(room.room_id, room);
            room_data = vec![];
        }
        room_data.push(line)
    }
    let room = Room::try_from(&room_data)?;
    rooms.insert(room.room_id, room);
    return Ok(rooms);
}
