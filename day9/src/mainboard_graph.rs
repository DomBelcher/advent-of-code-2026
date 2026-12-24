use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

use crate::{
    coords::Coords,
    direction::{self, Direction},
    mainboard::Mainboard,
    tile::Tile,
    trace::{self, Trace},
};

pub struct MainboardGraph {
    pub width: i32,
    pub height: i32,
    pub graph: HashMap<Coords, Vec<Coords>>,
    pub tiles: HashMap<Coords, Tile>,
    pub traces: HashMap<Coords, Trace>,
    pub damaged_count: usize,
    pub possible_traces: HashMap<Coords, HashSet<Trace>>,
}

impl MainboardGraph {
    pub fn simple_repair(&mut self) -> usize {
        let mut to_register = vec![];
        for (coords, poss_traces) in self.possible_traces.iter() {
            println!("Position {}: possibilities: {:?}", coords, poss_traces);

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
        to_register.into_iter().for_each(|(coords, trace)| {
            self.register_trace(&coords, trace);
        });

        return n_repairs_made;
    }

    fn register_trace(&mut self, coords: &Coords, trace: Trace) {
        self.possible_traces.remove(coords);
        self.tiles.insert(coords.clone(), Tile::from(&trace));
        self.traces.insert(coords.clone(), trace.clone());

        let trace_connections = trace
            .connections()
            .into_iter()
            .map(|dir| (coords.step(&dir), dir))
            .collect::<Vec<_>>();

        for (connected_coords, direction) in trace_connections {
            if self.traces.contains_key(&connected_coords) {
                continue;
            }

            self.graph
                .entry(connected_coords.clone())
                .and_modify(|next_connections: &mut Vec<Coords>| {
                    next_connections.push(coords.clone())
                })
                .or_insert(vec![coords.clone()]);

            self.possible_traces
                .entry(connected_coords.clone())
                .and_modify(|possibilities: &mut HashSet<Trace>| {
                    Trace::impossible_traces_for(&direction)
                        .iter()
                        .for_each(|impossible_trace| {
                            possibilities.remove(impossible_trace);
                        });
                    if possibilities.len() == 0 {
                        panic!("Registering trace {:?} at coords {} caused error: no possible traces left at coords {}", trace, coords, connected_coords)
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
        };

        let mut to_register = vec![];

        for (tile_coords, tile) in mainboard.tiles.iter() {
            if let Ok(trace) = Trace::try_from(tile) {
                to_register.push((tile_coords.clone(), trace));
            } else if tile == &Tile::Damaged {
                println!("Tile at {} is damaged", tile_coords);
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

                println!("Possible traces: {:?}", possible_tile_traces);

                mainboard
                    .possible_traces
                    .insert(tile_coords.clone(), possible_tile_traces);
            }

            let trace_connections = tile.connections();
            if let Some(connections) = trace_connections {
                let connected_coords = connections
                    .iter()
                    .map(|dir| tile_coords.step(dir))
                    .collect::<Vec<_>>();

                // connected_coords.iter().for_each(|connected_coord| {
                //     graph
                //         .entry(connected_coord.clone())
                //         .and_modify(|next_connections: &mut Vec<Coords>| {
                //             next_connections.push(tile_coords.clone())
                //         })
                //         .or_insert(vec![tile_coords.clone()]);
                // });

                mainboard
                    .graph
                    .insert(tile_coords.clone(), connected_coords);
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
                write!(
                    f,
                    "{}",
                    self.tiles
                        .get(&Coords::new(line, col))
                        .expect("no gaps in mainboard")
                )?;
            }
            writeln!(f, "")?;
        }
        writeln!(f, "{}", banner)?;
        return Ok(());
    }
}
