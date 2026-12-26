use std::collections::{HashMap, HashSet};

use crate::{
    direction::Direction,
    path::{Path, PathTerminus},
    room::Room,
};

// fn solve(
//     room: &Room,
//     recursion_depth: usize,
//     mundane_paths: &HashMap<char, HashMap<PathTerminus, Vec<Path>>>,
// ) {
//     let mut path_cache = HashSet::new();

// }

pub fn find_entrypoints_for(
    room: char,
    rooms: &HashMap<char, Room>,
    recursion_depth: usize,
    mundane_paths: &HashMap<char, HashMap<PathTerminus, Vec<Path>>>,
    direction: &Direction,
) {
    let mut entrypoint_cache = HashSet::new();
    let has_entrypoint = find_entrypoints_for__cached(
        room,
        rooms,
        recursion_depth,
        mundane_paths,
        direction,
        &mut entrypoint_cache,
    );
    println!("has_entrypoint: {}", has_entrypoint);
    println!("{:?}", entrypoint_cache);
    //     return entrypoint_cache
    //         .iter()
    //         .filter(|(rd, _)| rd == recursion_depth);
}

fn find_entrypoints_for__cached(
    room_id: char,
    rooms: &HashMap<char, Room>,
    recursion_depth: usize,
    mundane_paths: &HashMap<char, HashMap<PathTerminus, Vec<Path>>>,
    direction: &Direction,
    entrypoint_cache: &mut HashSet<(usize, char)>,
) -> bool {
    if entrypoint_cache.contains(&(recursion_depth, room_id)) {
        return true;
    }
    if recursion_depth == 0 {
        return mundane_paths.get(&room_id).is_some_and(|paths| {
            paths.contains_key(&PathTerminus {
                direction: direction.clone(),
                door_idx: 0,
            })
        });
    }
    let room = rooms.get(&room_id).expect("Room should exist");

    let mut found = false;
    for subroom_id in room.get_rooms_in_dir(direction).iter() {
        // let subroom = rooms.get(&subroom_id);
        let subroom_has_path = find_entrypoints_for__cached(
            *subroom_id,
            rooms,
            recursion_depth - 1,
            mundane_paths,
            direction,
            entrypoint_cache,
        );
        if subroom_has_path {
            entrypoint_cache.insert((recursion_depth - 1, *subroom_id));
            entrypoint_cache.insert((recursion_depth, room_id));
            // return true;
            found = true;
        }
    }

    return found;
}
