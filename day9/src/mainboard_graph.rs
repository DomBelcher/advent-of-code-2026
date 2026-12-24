use colored::Colorize;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

use crate::{coords::Coords, direction::Direction, mainboard::Mainboard, tile::Tile, trace::Trace};

#[derive(Clone)]
pub struct MainboardGraph {
    pub width: i32,
    pub height: i32,
    pub graph: HashMap<Coords, HashSet<Coords>>,
    pub tiles: HashMap<Coords, Tile>,
    pub traces: HashMap<Coords, Trace>,
    pub damaged_count: usize,
    pub possible_traces: HashMap<Coords, HashSet<Trace>>,
    pub highlights: HashSet<Coords>,
}

/**
 * there's a bunch of optimisation that could probably be made here
 * the graph might not be necessary
 * it might be faster to just traverse the path based on trace directions
 * it's probably possible to reduce the number of maps & sets on this as well
 * to save on cost of cloning
 * it's probably possible to optimise the try_repair code a lot
 * knowing it can be solved with recursion_depth=0
 */
impl MainboardGraph {
    pub fn advanced_repair(&mut self, recursion_depth: usize) -> usize {
        let mut impossible_traces = vec![];

        for (coords, possible_traces) in self.possible_traces.iter() {
            if possible_traces.len() == 0 {
                // panic!("No possible traces for coords {}", coords);
            }

            if possible_traces.len() < 2 {
                continue;
            }

            for possible_trace in possible_traces {
                let mut mainboard_with_trace = self.clone();
                let potentially_valid = mainboard_with_trace.try_repair(
                    coords.clone(),
                    possible_trace.clone(),
                    recursion_depth,
                );
                if !potentially_valid {
                    impossible_traces.push((coords.clone(), possible_trace.clone()));
                }
            }
        }

        for (coords, trace) in impossible_traces {
            println!("Eliminated possibility {:?} at {}", trace, coords);
            self.possible_traces.entry(coords).and_modify(|trace_set| {
                trace_set.remove(&trace);
            });
        }

        return 0;
    }

    fn try_repair(&mut self, repair_coords: Coords, trace: Trace, recursion_depth: usize) -> bool {
        // println!("Trying repair of {:?} at {}", trace, repair_coords);
        let repair_accepted = self.register_trace(&repair_coords, trace.clone());
        // println!("Repair accepted: {}", repair_accepted);

        if !repair_accepted {
            return false;
        }
        let n_repairs = self.simple_repair();
        if n_repairs.is_none() {
            // println!("Repair failed");
            return false;
        } else if n_repairs == Some(0) && recursion_depth > 0 {
            return trace
                .connections()
                .iter()
                .map(|dir| repair_coords.step(dir))
                .flat_map(|adjacent| {
                    self.possible_traces
                        .get(&adjacent)
                        .map(|s| s.clone())
                        .unwrap_or(HashSet::new())
                        .into_iter()
                        .map(move |potential_trace| (adjacent.clone(), potential_trace))
                })
                .all(|(adjacent_coords, potential_trace)| {
                    let mut mainboard_with_trace = self.clone();
                    return mainboard_with_trace.try_repair(
                        adjacent_coords,
                        potential_trace,
                        recursion_depth - 1,
                    );
                });
        }
        // println!("Repair succeeded");
        // println!("{:?}", self);
        return true;
    }

    pub fn simple_repair(&mut self) -> Option<usize> {
        let mut to_register = vec![];
        for (coords, poss_traces) in self.possible_traces.iter() {
            // println!("Position {}: possibilities: {:?}", coords, poss_traces);

            if poss_traces.len() == 1 {
                to_register.push((
                    coords.clone(),
                    poss_traces.into_iter().next().expect("Length is 1").clone(),
                ));
                continue;
            }

            // can we repair based on connections?
        }
        let n_repairs_made = to_register.len();
        let mut valid_repairs = true;
        to_register.into_iter().for_each(|(coords, trace)| {
            // println!("registering trace {:?} at {}", trace, coords);
            valid_repairs = valid_repairs && self.register_trace(&coords, trace);
        });

        return match valid_repairs {
            true => Some(n_repairs_made),
            false => None,
        };
    }

    pub fn register_trace(&mut self, coords: &Coords, trace: Trace) -> bool {
        if self.would_create_loop(coords, &trace, false) {
            self.would_create_loop(coords, &trace, true);
            self.highlights.insert(coords.clone());
            // println!("Trace {:?} at coords {} would create loop", trace, coords);
            return false;
        }

        self.possible_traces.remove(coords);
        self.tiles.insert(coords.clone(), Tile::from(&trace));
        self.traces.insert(coords.clone(), trace.clone());

        let trace_connections = trace
            .connections()
            .into_iter()
            .map(|dir| (coords.step(&dir), dir))
            .collect::<Vec<_>>();

        let conns = trace_connections
            .iter()
            .map(|(c, _)| c)
            .collect::<HashSet<_>>();

        for (connected_coords, direction) in trace_connections {
            if self.traces.contains_key(&connected_coords) {
                continue;
            }

            // add connected coords to connections for current position
            self.graph
                .entry(coords.clone())
                .and_modify(|connections: &mut HashSet<Coords>| {
                    connections.insert(connected_coords.clone());
                })
                .or_insert(HashSet::from([connected_coords.clone()]));

            // add current position to connections for connected coords
            self.graph
                .entry(connected_coords.clone())
                .and_modify(|next_connections: &mut HashSet<Coords>| {
                    next_connections.insert(coords.clone());
                })
                .or_insert(HashSet::from([coords.clone()]));

            self.possible_traces
                .entry(connected_coords.clone())
                .and_modify(|possibilities: &mut HashSet<Trace>| {
                    Trace::impossible_traces_for(&direction)
                        .iter()
                        .for_each(|impossible_trace| {
                            possibilities.remove(impossible_trace);
                        });
                    if possibilities.len() == 0 {
                        // panic!("Registering trace {:?} at coords {} caused error: no possible traces left at coords {}", trace, coords, connected_coords)
                    }
                })
                .or_insert(
                    Trace::possible_traces_for(&direction)
                        .into_iter()
                        .collect::<HashSet<_>>(),
                );
        }

        trace.impossible_connections().iter().for_each(|direction| {
            let adjacent_coords = coords.step(&direction);
            Trace::possible_traces_for(direction)
                .iter()
                .for_each(|impossible_trace| {
                    self.possible_traces
                        .entry(adjacent_coords.clone())
                        .and_modify(|trace_set| {
                            trace_set.remove(impossible_trace);
                        });
                });
        });
        return true;
    }

    fn would_create_loop(&mut self, coords: &Coords, trace: &Trace, with_hightlight: bool) -> bool {
        if self.possible_traces.len() == 1 && self.possible_traces.contains_key(coords) {
            // doesn't matter if it would create a loop if this completes the full loop
            return false;
        }

        let ends = trace
            .connections()
            .iter()
            .map(|direction| coords.step(direction))
            .collect::<Vec<_>>();

        if !self.traces.contains_key(&ends[0]) || !self.traces.contains_key(&ends[1]) {
            // no trace for one of the potential loop ends, cannot be a loop
            return false;
        }

        let end_coords = self.follow_trace_path(&ends[0], with_hightlight);

        if end_coords == ends[1] {
            // println!("Loop for {:?} at {}", trace, coords);
            // let mut highlight_board = self.clone();
            // highlight_board.follow_trace_path(&ends[0], true);
            // println!("{:?}", highlight_board);
        }
        return end_coords == ends[1];
    }

    fn follow_trace_path(&mut self, start_coords: &Coords, with_hightlight: bool) -> Coords {
        let mut prev_coords = start_coords.clone();
        let mut current_coords = start_coords.clone();
        let mut path = vec![];

        loop {
            path.push(current_coords.clone());
            if with_hightlight {
                // println!("{}", current_coords);
                self.highlights.insert(current_coords.clone());
            }

            let connected_coords = self
                .graph
                .get(&current_coords)
                .expect("should have connected coords");
            // if connected_coords.is_none() {
            //     panic!("Should have connected coords");
            //     break;
            // }
            // let connected_coords = connected_coords.expect("is some");
            if connected_coords.len() > 2 {
                // println!(
                //     "Too many connections on coords {}: {:?}",
                //     current_coords, connected_coords
                // );
                break;
            } else if connected_coords.len() < 2 {
                // println!("Fewer than 2 connected coords: {:?}", connected_coords);
                break;
            }

            if let Some(next_coords) = connected_coords
                .iter()
                .filter(|c| c != &&prev_coords)
                .filter(|c| self.traces.contains_key(*c))
                .next()
            {
                prev_coords = current_coords;
                current_coords = next_coords.clone();

                if &current_coords == start_coords {
                    panic!("formed loop");
                    break;
                }
            } else {
                // panic!("No new connected_coord to move to");
                break;
            }
        }

        // println!("{:?}", path);
        return current_coords;
    }

    pub fn get_print_cost(&self) -> i64 {
        fn position_cost(pos: &(i32, i32)) -> i64 {
            return 1 + pos.0 as i64 + pos.1 as i64 * 1000;
        }

        let mut total = 0;

        for (tile_coords, tile) in self.tiles.iter() {
            let tile_cost = tile.tile_cost();
            if tile_cost.is_none() {
                continue;
            }
            total += tile_cost.expect("is some") as i64 * position_cost(&tile_coords.vals());
        }

        return total;
    }
}

impl From<&Mainboard> for MainboardGraph {
    fn from(board: &Mainboard) -> Self {
        let possible_traces = HashMap::new();
        let graph = HashMap::new();

        let tiles = board
            .tiles
            .iter()
            .map(|(coord_pair, trace)| {
                return (Coords::new(coord_pair.0, coord_pair.1), trace.clone());
            })
            .collect::<HashMap<Coords, Tile>>();

        let mut mainboard = MainboardGraph {
            width: board.width,
            height: board.height,
            graph,
            tiles,
            damaged_count: board.damaged_count,
            possible_traces,
            traces: HashMap::new(),
            highlights: HashSet::new(),
        };

        let mut to_register = vec![];

        for (tile_coords, tile) in mainboard.tiles.iter() {
            if let Ok(trace) = Trace::try_from(tile) {
                to_register.push((tile_coords.clone(), trace));
            } else if tile == &Tile::Damaged {
                // println!("Tile at {} is damaged", tile_coords);
                let mut possible_tile_traces = Trace::all();

                Direction::ALL.iter().for_each(|direction| {
                    let adjacent_coords = tile_coords.step(direction);
                    let adjacent_tile = board.get_tile(&adjacent_coords.vals());

                    if let Ok(adjacent_trace) = Trace::try_from(&adjacent_tile) {
                        // adjacent tile is a trace
                        // does it connect via direction?
                        // if not, remove relevant traces
                        if !adjacent_trace.connects_from(direction) {
                            Trace::possible_traces_for(&direction.opposite())
                                .iter()
                                .for_each(|impossible_trace| {
                                    possible_tile_traces.remove(impossible_trace);
                                });
                        }
                    } else if adjacent_tile == Some(&Tile::Obstruction) || adjacent_tile == None {
                        // remove all traces that connect with opposite direction
                        Trace::possible_traces_for(&direction.opposite())
                            .iter()
                            .for_each(|impossible_trace| {
                                possible_tile_traces.remove(impossible_trace);
                            });
                    }
                    // else adjacent tile is a damaged trace, does not affect options for this tile
                });

                // println!("Possible traces: {:?}", possible_tile_traces);

                mainboard
                    .possible_traces
                    .insert(tile_coords.clone(), possible_tile_traces);
            }

            let trace_connections = tile.connections();
            if let Some(connections) = trace_connections {
                let connected_coords = connections
                    .iter()
                    .map(|dir| tile_coords.step(dir))
                    .collect::<HashSet<_>>();

                // connected_coords.iter().for_each(|connected_coord| {
                //     graph
                //         .entry(connected_coord.clone())
                //         .and_modify(|next_connections: &mut Vec<Coords>| {
                //             next_connections.push(tile_coords.clone())
                //         })
                //         .or_insert(vec![tile_coords.clone()]);
                // });

                // mainboard
                //     .graph
                //     .insert(tile_coords.clone(), connected_coords);
            }
        }

        for (coords, trace) in to_register {
            mainboard.register_trace(&coords, trace);
        }

        return mainboard;
    }
}

impl Debug for MainboardGraph {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let banner = "=".repeat(self.width as usize);
        writeln!(f, "{}", banner)?;

        for line in 0..self.height {
            for col in 0..self.width {
                let coords = Coords::new(line, col);
                if self.highlights.contains(&coords) {
                    let s = format!(
                        "{}",
                        self.tiles
                            .get(&Coords::new(line, col))
                            .expect("no gaps in mainboard")
                    );
                    write!(f, "{}", s.red())?;
                } else {
                    write!(
                        f,
                        "{}",
                        self.tiles
                            .get(&Coords::new(line, col))
                            .expect("no gaps in mainboard")
                    )?;
                }
            }
            writeln!(f, "")?;
        }
        writeln!(f, "{}", banner)?;
        return Ok(());
    }
}
