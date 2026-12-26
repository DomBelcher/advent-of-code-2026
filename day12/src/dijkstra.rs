use std::collections::{HashMap, HashSet};

use crate::{
    coords::Coords,
    direction::{ALL_DIRECTIONS, Direction},
    path::{Path, PathTerminus},
    room::Room,
    tile::Tile,
    warehouse_coords::WarehouseCoords,
};
const A_BIG_NUMBER: usize = usize::MAX / 2;

pub fn dijkstra_room_mundane(room: &Room) -> HashMap<PathTerminus, Vec<Path>> {
    let mut paths = HashMap::new();
    for start_dir in ALL_DIRECTIONS {
        let terminus = PathTerminus {
            direction: start_dir.clone(),
            door_idx: 0,
        };
        let terminus_paths = dijkstra_mundane(room, start_dir);
        if terminus_paths.len() > 0 {
            paths.insert(terminus, terminus_paths);
        }
    }
    return paths;
}

pub fn dijkstra_mundane(room: &Room, start_dir: Direction) -> Vec<Path> {
    let mut paths = vec![];
    let room_size = room.size;
    let start_loc = start_dir.get_door_loc(room_size);

    let end_locs = start_dir
        .others()
        .map(|end_dir| (end_dir.get_door_loc(room_size), end_dir))
        .into_iter()
        .collect::<HashMap<Coords, Direction>>();

    let mut open_set = HashSet::<Coords>::new();
    let mut g_scores = HashMap::<Coords, usize>::new();
    // let mut f_scores = HashMap::<(usize, usize), usize>::new();

    open_set.insert(start_loc.clone());
    g_scores.insert(start_loc.clone(), 0);

    while open_set.len() > 0 {
        let current = open_set
            .iter()
            .min_by_key(|loc| g_scores.get(loc).unwrap_or(&A_BIG_NUMBER))
            .expect("Open set has items")
            .clone();
        open_set.remove(&current);

        let current_g_score = *g_scores.get(&current).expect("Should have G score");

        if end_locs.contains_key(&current) {
            paths.push(Path::new(
                0,
                start_dir.clone(),
                0,
                end_locs.get(&current).expect("Is some").clone(),
                current_g_score,
            ));
        }

        for direction in ALL_DIRECTIONS {
            let neighbour = current.step(&direction);
            if room.get_tile(&neighbour) != Some(&Tile::Empty) {
                continue;
            }

            let tentative_g = current_g_score + 1;
            if &tentative_g < g_scores.get(&neighbour).unwrap_or(&A_BIG_NUMBER) {
                g_scores.insert(neighbour.clone(), tentative_g);

                if !open_set.contains(&neighbour) {
                    open_set.insert(neighbour);
                }
            }
        }
    }

    return paths;
}

pub fn dijkstra_room_recursive(
    room: &Room,
    recursion_depth: usize,
    room_paths: &HashMap<char, HashMap<PathTerminus, Vec<Path>>>,
) -> HashMap<PathTerminus, Vec<Path>> {
    let n_doors = room.n_doors(recursion_depth);
    let n_doors_per_subroom = room.n_doors(recursion_depth - 1);

    let mut paths = HashMap::new();
    // let mut terminus_paths = HashMap::new();

    let mut all_end_locations = HashSet::new();

    // for door_idx in 0..n_doors {
    for end_dir in ALL_DIRECTIONS {
        for edge_room_coords in room.get_coords_in_dir(&end_dir) {
            let edge_subroom = room
                .get_recursive_room(&edge_room_coords)
                .expect("Should have subroom");

            if let Some(subroom_paths) = room_paths.get(&edge_subroom) {
                for (edge_terminus, _) in subroom_paths {
                    if edge_terminus.direction != end_dir {
                        continue;
                    }
                    all_end_locations.insert(WarehouseCoords::at_edge(
                        end_dir.clone(),
                        edge_room_coords.normal_to(&end_dir),
                        edge_terminus.door_idx,
                        room.size,
                    ));
                }
            }
        }

        // all_end_locations.insert(WarehouseCoords::at_edge(
        //     start_dir,
        //     edge_subroom_idx,
        //     door_idx % n_doors_per_subroom,
        //     room.size,
        // ));
    }
    // }
    // }

    // println!("End locations: {:?}", all_end_locations);

    // let start_location = WarehouseCoords::at_edge(Direction::Left, 2, 0, room.size);
    // let paths = dijkstra_recursive(
    //     room,
    //     &start_location,
    //     &all_end_locations,
    //     recursion_depth,
    //     room_paths,
    // );

    for start_dir in ALL_DIRECTIONS {
        for edge_room_coords in room.get_coords_in_dir(&start_dir) {
            let edge_subroom = room
                .get_recursive_room(&edge_room_coords)
                .expect("Should have subroom");

            if let Some(subroom_paths) = room_paths.get(&edge_subroom) {
                for (edge_terminus, _) in subroom_paths {
                    if edge_terminus.direction != start_dir {
                        continue;
                    }
                    let start_location = WarehouseCoords::at_edge(
                        start_dir.clone(),
                        edge_room_coords.normal_to(&start_dir),
                        edge_terminus.door_idx,
                        room.size,
                    );
                    all_end_locations.remove(&start_location);

                    let terminus_paths = dijkstra_recursive(
                        room,
                        &start_location,
                        &all_end_locations,
                        recursion_depth,
                        room_paths,
                    );
                    if terminus_paths.len() > 0 {
                        paths.insert(edge_terminus.clone(), terminus_paths);
                    }
                    all_end_locations.insert(start_location);
                    // let start_location = WarehouseCoords::at_edge(
                    //     start_dir.clone(),
                    //     room_idx,
                    //     door_idx % n_doors_per_subroom,
                    //     room.size,
                    // );
                }
            }
        }
    }

    // println!("End locations: {:?}", all_end_locations);
    // for door_idx in 0..room.n_doors(recursion_depth) {
    //     let room_idx = door_idx / n_doors_per_subroom;

    //     for start_dir in ALL_DIRECTIONS {
    //         let start_location = WarehouseCoords::at_edge(
    //             start_dir.clone(),
    //             room_idx,
    //             door_idx % n_doors_per_subroom,
    //             room.size,
    //         );
    //         all_end_locations.remove(&start_location);

    //         let start_terminus = PathTerminus {
    //             direction: start_location.direction.clone(),
    //             door_idx: door_idx,
    //         };

    //         let terminus_paths = dijkstra_recursive(
    //             room,
    //             &start_location,
    //             &all_end_locations,
    //             recursion_depth,
    //             room_paths,
    //         );
    //         if terminus_paths.len() > 0 {
    //             paths.insert(start_terminus, terminus_paths);
    //         }

    //         // paths.insert(room.get_tile(coords), terminus_paths);
    //         // paths.append(&mut dijkstra_recursive(
    //         //     room,
    //         //     &start_location,
    //         //     &all_end_locations,
    //         //     recursion_depth,
    //         //     room_paths,
    //         // ));
    //         all_end_locations.insert(start_location);
    //     }
    // }

    return paths;
}

fn dijkstra_recursive(
    room: &Room,
    start_location: &WarehouseCoords,
    end_locations: &HashSet<WarehouseCoords>,
    recursion_depth: usize,
    room_paths: &HashMap<char, HashMap<PathTerminus, Vec<Path>>>,
) -> Vec<Path> {
    let n_doors = room.n_doors(recursion_depth);
    let n_doors_per_subroom = room.n_doors(recursion_depth - 1);

    let mut paths = vec![];
    // let start_loc = WarehouseCoords::at_edge(start_dir.clone(), start_door_idx, room.size);

    let mut open_set = HashSet::<WarehouseCoords>::new();
    let mut g_scores = HashMap::<WarehouseCoords, usize>::new();
    // let mut f_scores = HashMap::<(usize, usize), usize>::new();

    open_set.insert(start_location.clone());
    g_scores.insert(start_location.clone(), 0);

    while open_set.len() > 0 {
        // println!("{:?}", open_set);
        let current = open_set
            .iter()
            .min_by_key(|loc| g_scores.get(loc).unwrap_or(&A_BIG_NUMBER))
            .expect("Open set has items")
            .clone();
        open_set.remove(&current);

        let current_g_score = *g_scores.get(&current).expect("Should have G score");

        if let Some(end_loc) = end_locations.get(&current) {
            // let new_path_start = PathTerminus {
            //     direction: start_location.direction.clone(),
            //     door_idx: start_location.edge_door_idx(n_doors_per_subroom),
            // };
            // let new_path_end = PathTerminus {
            //     direction: end_loc.direction.clone(),
            //     door_idx: end_loc.edge_door_idx(n_doors_per_subroom),
            // };
            let new_path = Path {
                start: start_location.as_terminus(),
                end: end_loc.as_terminus(),
                steps: current_g_score,
            };
            paths.push(new_path);
            // paths.entry(new_path_start).and_modify(||)
        }

        // let next_room = current.move_room(room.size);
        // if next_room.is_none() {
        //     continue;
        // }
        // let next_room_entry = next_room.expect("is some");

        let subroom_id = room
            .get_recursive_room(&current.room_coords)
            .expect("Should be a valid room");
        let subroom_paths = room_paths.get(&subroom_id).expect("Should have paths");
        let current_start = current.as_terminus();

        // println!("Current state: {:?} - subroom {}", current, subroom_id);
        // println!("subroom paths {:?}", subroom_paths);

        // for path in subroom_paths {
        if let Some(terminus_paths) = subroom_paths.get(&current_start) {
            for path in terminus_paths {
                let neighbour = path
                    .opposte_end(&current_start)
                    .expect("Should have other end")
                    .to_warehouse_coords(current.room_coords.clone());
                // println!("Reached {:?} via subroom path", neighbour);

                let tentative_g = current_g_score + path.steps;
                if &tentative_g < g_scores.get(&neighbour).unwrap_or(&A_BIG_NUMBER) {
                    g_scores.insert(neighbour.clone(), tentative_g);

                    if !open_set.contains(&neighbour) {
                        open_set.insert(neighbour.clone());
                    }
                }

                if let Some(next_room) = neighbour.move_room(room.size) {
                    // println!("Reached {:?} via moving room", next_room);

                    let next_tentative_g = tentative_g + 1;
                    if &next_tentative_g < g_scores.get(&next_room).unwrap_or(&A_BIG_NUMBER) {
                        g_scores.insert(next_room.clone(), next_tentative_g);

                        if !open_set.contains(&next_room) {
                            open_set.insert(next_room);
                        }
                    }
                }
            }
        }
    }

    // println!("G scores: {:?}", g_scores);

    return paths;
}
