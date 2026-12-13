use std::collections::{HashMap, HashSet};

use crate::heuristics::max_location_distance;
use crate::instruction::Instruction;
use crate::location::Location;
use crate::tile::Tile;

type RegionGraph = HashMap<Location, HashMap<Instruction, Location>>;

pub struct Region {
    pub robot_locations: HashSet<Location>,
    pub tiles: HashMap<Location, Tile>,
    pub graph: RegionGraph,
}

const A_BIG_NUMBER: i32 = i32::MAX / 2;

impl Region {
    pub fn broadcast_a_star(&self) -> Option<i32> {
        let start_locations = self
            .robot_locations
            .iter()
            .map(|loc| loc.clone())
            .collect::<Vec<Location>>();
        let end_locations = start_locations
            .iter()
            .map(|robot_loc| {
                self.find_connected_shelters(robot_loc)
                    .get(0)
                    .map(|loc| loc.clone())
            })
            .collect::<Option<Vec<Location>>>()?;

        if start_locations.len() != end_locations.len() {
            return None;
        }

        println!("Start locations: {:?}", start_locations);
        println!("End locations: {:?}", end_locations);

        let mut open_set = HashSet::new();
        let mut g_scores = HashMap::new();
        let mut f_scores = HashMap::new();

        open_set.insert(start_locations.clone());
        g_scores.insert(start_locations.clone(), 0);
        f_scores.insert(
            start_locations.clone(),
            max_location_distance(&start_locations, &end_locations)?,
        );

        while open_set.len() > 0 {
            let current = open_set
                .iter()
                .min_by(|a, b| {
                    f_scores
                        .get(*a)
                        .unwrap_or(&A_BIG_NUMBER)
                        .cmp(f_scores.get(*b).unwrap_or(&A_BIG_NUMBER))
                })
                .expect("open set has len > 0 and i32 has a total ordering")
                .clone();

            // println!("Current step: {:?}", current);

            if current == end_locations {
                return g_scores.get(&current).map(|v| *v);
            }

            let neighbours = Instruction::ALL
                .iter()
                .map(|instruction| self.broadcast_step(&current, instruction))
                .collect::<Vec<Vec<Location>>>();

            open_set.remove(&current);

            for adjacent in neighbours {
                let tentative_g = g_scores.get(&current).unwrap_or(&A_BIG_NUMBER) + 1;
                if &tentative_g < g_scores.get(&adjacent).unwrap_or(&A_BIG_NUMBER) {
                    g_scores.insert(adjacent.clone(), tentative_g);
                    f_scores.insert(
                        adjacent.clone(),
                        tentative_g + max_location_distance(&adjacent, &end_locations)?,
                    );
                    if !open_set.contains(&adjacent) {
                        open_set.insert(adjacent.clone());
                    }
                }
            }
        }

        return None;
    }

    pub fn a_star(&self, start_location: &Location, end_location: &Location) -> Option<i32> {
        let mut open_set = HashSet::new();
        let mut g_scores = HashMap::new();
        let mut f_scores = HashMap::new();

        open_set.insert(start_location.clone());
        g_scores.insert(start_location.clone(), 0);
        f_scores.insert(
            start_location.clone(),
            start_location.distance(end_location),
        );

        while open_set.len() > 0 {
            let current = open_set
                .iter()
                .min_by(|a, b| {
                    f_scores
                        .get(a)
                        .unwrap_or(&A_BIG_NUMBER)
                        .cmp(f_scores.get(b).unwrap_or(&A_BIG_NUMBER))
                })
                .expect("open set has len > 0 and i32 has a total ordering")
                .clone();

            if &current == end_location {
                return g_scores.get(&current).map(|v| *v);
            }

            open_set.remove(&current);

            for adjacent in self.graph.get(&current).unwrap_or(&HashMap::new()).values() {
                let tentative_g = g_scores.get(&current).unwrap_or(&A_BIG_NUMBER) + 1;
                if &tentative_g < g_scores.get(&adjacent).unwrap_or(&A_BIG_NUMBER) {
                    g_scores.insert(adjacent.clone(), tentative_g);
                    f_scores.insert(
                        adjacent.clone(),
                        tentative_g + end_location.distance(&adjacent),
                    );
                    if !open_set.contains(adjacent) {
                        open_set.insert(adjacent.clone());
                    }
                }
            }
        }

        return None;
    }

    fn connected_shelters(
        &self,
        start_location: &Location,
        visited: &mut HashSet<Location>,
    ) -> Vec<Location> {
        if visited.contains(start_location) {
            return vec![];
        }
        visited.insert(start_location.clone());
        // println!("scanning tile {}", start_location);
        if self.tiles.get(start_location) == Some(&Tile::Shelter) {
            return vec![start_location.clone()];
        }

        return self
            .graph
            .get(start_location)
            .map_or(vec![], |adjacent_locations| {
                adjacent_locations
                    .values()
                    .flat_map(|adjacent| self.connected_shelters(adjacent, visited))
                    .collect()
            });
    }

    pub fn broadcast_step(
        &self,
        from_locs: &Vec<Location>,
        instruction: &Instruction,
    ) -> Vec<Location> {
        return from_locs
            .iter()
            .map(|loc| self.step(loc, instruction))
            .collect::<Vec<Location>>();
    }

    pub fn step(&self, from_loc: &Location, instruction: &Instruction) -> Location {
        let next_location = from_loc.step(instruction);
        let tile = self.tiles.get(&next_location);
        return match tile {
            Some(Tile::Path) => next_location,
            Some(Tile::Shelter) => next_location,
            Some(Tile::Robot) => next_location, // this is only allowed because we know the robots never cross paths
            _ => from_loc.clone(),
        };
    }

    pub fn find_connected_shelters(&self, start_location: &Location) -> Vec<Location> {
        return self.connected_shelters(start_location, &mut HashSet::new());
    }
}

impl TryFrom<&Vec<&str>> for Region {
    type Error = ();
    fn try_from(region_data: &Vec<&str>) -> Result<Self, Self::Error> {
        let mut robot_locations = HashSet::new();
        let mut tiles = HashMap::new();

        for (row_idx, data_line) in region_data.iter().enumerate() {
            for (col_idx, tile_char) in data_line.chars().enumerate() {
                let tile = Tile::try_from(tile_char)?;
                let location = Location::from((col_idx, row_idx));
                if tile == Tile::Robot {
                    robot_locations.insert(location.clone());
                }
                tiles.insert(location, tile);
            }
        }
        let graph = build_graph(&tiles);

        return Ok(Region {
            robot_locations,
            tiles,
            graph,
        });
    }
}

fn build_graph(tile_map: &HashMap<Location, Tile>) -> RegionGraph {
    let mut graph = RegionGraph::new();

    for (location, _) in tile_map.iter() {
        let adjacent = Instruction::ALL
            .iter()
            .map(|instruction| {
                let loc = location.step(&instruction);
                let next_tile = tile_map.get(&loc);

                return match next_tile {
                    Some(&Tile::Path) => Some((instruction.clone(), loc)),
                    Some(&Tile::Shelter) => Some((instruction.clone(), loc)),
                    _ => None,
                };
                // if next_tile.
                // if tile_map.contains_key(&loc) {
                //     return Some((instruction.clone(), loc));
                // }
                // return None;
            })
            .filter(|maybe_adjacent| maybe_adjacent.is_some())
            .map(|maybe_adjacent| maybe_adjacent.unwrap())
            .collect();
        graph.insert(location.clone(), adjacent);
    }

    return graph;
}
