use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

use crate::trace::Trace;

const CORNER_TRACES: [Trace; 4] = [
    Trace::RightDown,
    Trace::LeftDown,
    Trace::RightUp,
    Trace::LeftUp,
];

#[derive(Clone)]
pub struct Mainboard {
    pub traces: HashMap<(i32, i32), Trace>,
    pub width: i32,
    pub height: i32,
    pub damaged_count: usize,
}

impl Mainboard {
    pub fn get_trace(&self, coords: &(i32, i32)) -> Option<&Trace> {
        return self.traces.get(coords);
    }

    pub fn get_print_cost(&self) -> i64 {
        fn position_cost(pos: &(i32, i32)) -> i64 {
            return 1 + pos.0 as i64 + pos.1 as i64 * 1000;
        }

        let mut total = 0;

        for (trace_coords, trace) in self.traces.iter() {
            let trace_cost = trace.tile_cost();
            if trace_cost.is_none() {
                continue;
            }
            total += trace_cost.expect("is some") as i64 * position_cost(trace_coords);
        }

        return total;
    }

    pub fn repair_corners(&mut self) {
        let corner_coords = [
            (0, 0),
            (0, self.width - 1),
            (self.height - 1, 0),
            (self.height - 1, self.width - 1),
        ];
        for (idx, corner_coord) in corner_coords.iter().enumerate() {
            self.traces.entry(*corner_coord).and_modify(|corner_trace| {
                if *corner_trace == Trace::Damaged {
                    *corner_trace = CORNER_TRACES[idx].clone();
                }
            });
        }
    }

    pub fn basic_repair(&mut self) -> usize {
        let mut total = 0;

        loop {
            let n_repairs = self.basic_repair_step();
            total += n_repairs;
            if n_repairs == 0 {
                break;
            }
        }
        return total;
    }

    pub fn basic_repair_step(&mut self) -> usize {
        let mut repairs = vec![];

        for (trace_coords, trace) in self.traces.iter() {
            if trace != &Trace::Damaged {
                continue;
            }
            let repaired = self.repair_trace(trace_coords);
            if repaired.is_some() {
                repairs.push((*trace_coords, repaired.expect("valid repair").clone()));
                // *trace = ;
            }
        }

        let n_repairs = repairs.len();
        for (repair_coords, repaired_trace) in repairs {
            self.apply_repair(repair_coords, repaired_trace);
        }
        return n_repairs;
    }

    // pub fn build_potential_trace_map(&self) -> Option<HashMap<(i32, i32), HashSet<Trace>>> {
    //     let mut possible_trace_map = HashMap::<(i32, i32), HashSet<Trace>>::new();
    //     self.traces.iter().for_each(|(trace_coords, trace)| {
    //         if trace != &Trace::Damaged {
    //             return;
    //         }
    //         possible_trace_map.insert(*trace_coords, self.get_potential_repairs_for(trace_coords));
    //     });

    //     let is_impossible = possible_trace_map
    //         .iter()
    //         .find(|(coords, possible_repairs)| {
    //             possible_repairs.len() == 0 && self.get_trace(coords) == Some(&Trace::Damaged)
    //         });
    //     // .is_some();
    //     if is_impossible.is_some() {
    //         //     println!("Conflict: {:?}", is_impossible);
    //         return None;
    //     }

    //     return Some(possible_trace_map);
    // }

    // pub fn repair(&mut self, depth: usize) -> bool {
    //     // println!("Depth: {}", depth);
    //     let possible_trace_map = self.build_potential_trace_map();
    //     if possible_trace_map.is_none() {
    //         return false;
    //     }
    //     let mut possible_trace_map = possible_trace_map.expect("is some");

    //     self.apply_unique_possible_repairs(&mut possible_trace_map);

    //     let mut solution = None;
    //     let min_possibilities = possible_trace_map
    //         .iter()
    //         .map(|(_, possible_repairs)| possible_repairs.len())
    //         .min();

    //     for (coords, possible_repairs) in possible_trace_map.iter_mut() {
    //         if Some(possible_repairs.len()) != min_possibilities {
    //             continue;
    //         }

    //         possible_repairs.retain(|possible_repair: &Trace| {
    //             if solution.is_some() {
    //                 return false;
    //             }

    //             let mut possible_mainboard = self.clone();
    //             possible_mainboard.apply_repair(*coords, possible_repair.clone());
    //             let success = possible_mainboard.repair(depth + 1);
    //             if possible_mainboard.damaged_count == 0 {
    //                 solution = Some(possible_mainboard);
    //                 return true;
    //             };
    //             if !success && depth == 0 {
    //                 println!(
    //                     "Eliminated possibility {:?} for coords {:?}",
    //                     possible_repair, coords
    //                 );
    //             }
    //             return success;
    //         });
    //         if solution.is_some() {
    //             break;
    //         }
    //     }
    //     if solution.is_some() {
    //         println!("Solution found: {:?}", solution);
    //     }

    //     self.apply_unique_possible_repairs(&mut possible_trace_map);

    //     return true;
    // }

    // pub fn apply_unique_possible_repairs(
    //     &mut self,
    //     possible_trace_map: &mut HashMap<(i32, i32), HashSet<Trace>>,
    // ) {
    //     possible_trace_map.retain(|coords, possible_repairs| {
    //         if possible_repairs.len() == 1 {
    //             self.apply_repair(*coords, possible_repairs.iter().next().unwrap().clone());
    //             return false;
    //         }
    //         return true;
    //     });
    // }

    pub fn apply_repair(&mut self, repair_coords: (i32, i32), repaired_trace: Trace) {
        if self.get_trace(&repair_coords) != Some(&Trace::Damaged) {
            return;
        }
        self.damaged_count -= 1;
        self.traces.insert(repair_coords, repaired_trace);
    }

    pub fn repair_trace(&self, trace_coords: &(i32, i32)) -> Option<Trace> {
        if self.get_trace(trace_coords) != Some(&Trace::Damaged) {
            return None;
        }
        if self.is_repairable_with_ld(trace_coords) {
            return Some(Trace::LeftDown);
        }
        if self.is_repairable_with_rd(trace_coords) {
            return Some(Trace::RightDown);
        }
        if self.is_repairable_with_lu(trace_coords) {
            return Some(Trace::LeftUp);
        }
        if self.is_repairable_with_ru(trace_coords) {
            return Some(Trace::RightUp);
        }
        if self.is_repairable_with_vert(trace_coords) {
            return Some(Trace::Vertical);
        }
        if self.is_repairable_with_horiz(trace_coords) {
            return Some(Trace::Horizontal);
        }

        return None;
    }

    fn is_repairable_with_ru(&self, trace_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_trace(&right_from(trace_coords));
        let left_tile = self.get_trace(&left_from(trace_coords));
        let up_tile = self.get_trace(&&up_from(trace_coords));
        let down_tile = self.get_trace(&down_from(trace_coords));

        if left_tile_connects(left_tile) || down_tile_connects(down_tile) {
            return false;
        }
        return can_connect_to_right_tile(right_tile) && can_connect_to_up_tile(up_tile);
        if !right_tile_connects(right_tile) || !up_tile_connects(up_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_rd(&self, trace_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_trace(&right_from(trace_coords));
        let left_tile = self.get_trace(&left_from(trace_coords));
        let up_tile = self.get_trace(&&up_from(trace_coords));
        let down_tile = self.get_trace(&down_from(trace_coords));

        if left_tile_connects(left_tile) || up_tile_connects(up_tile) {
            return false;
        }
        return can_connect_to_right_tile(right_tile) && can_connect_to_down_tile(down_tile);
        if !right_tile_connects(right_tile) || !down_tile_connects(down_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_lu(&self, trace_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_trace(&right_from(trace_coords));
        let left_tile = self.get_trace(&left_from(trace_coords));
        let up_tile = self.get_trace(&&up_from(trace_coords));
        let down_tile = self.get_trace(&down_from(trace_coords));

        if right_tile_connects(right_tile) || down_tile_connects(down_tile) {
            return false;
        }
        return can_connect_to_left_tile(left_tile) && can_connect_to_up_tile(up_tile);
        if !left_tile_connects(left_tile) || !up_tile_connects(up_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_ld(&self, trace_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_trace(&right_from(trace_coords));
        let left_tile = self.get_trace(&left_from(trace_coords));
        let up_tile = self.get_trace(&up_from(trace_coords));
        let down_tile = self.get_trace(&down_from(trace_coords));

        if right_tile_connects(right_tile) || up_tile_connects(up_tile) {
            return false;
        }
        return can_connect_to_left_tile(left_tile) && can_connect_to_down_tile(down_tile);
        if !left_tile_connects(left_tile) || !down_tile_connects(down_tile) {
            return false;
        }
        return true;
    }

    fn is_repairable_with_vert(&self, trace_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_trace(&right_from(trace_coords));
        let left_tile = self.get_trace(&left_from(trace_coords));
        let up_tile = self.get_trace(&&up_from(trace_coords));
        let down_tile = self.get_trace(&down_from(trace_coords));

        if right_tile_connects(right_tile) || left_tile_connects(left_tile) {
            return false;
        }
        return can_connect_to_up_tile(up_tile) && can_connect_to_down_tile(down_tile);

        if !up_tile_connects(up_tile) || !down_tile_connects(down_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_horiz(&self, trace_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_trace(&right_from(trace_coords));
        let left_tile = self.get_trace(&left_from(trace_coords));
        let up_tile = self.get_trace(&&up_from(trace_coords));
        let down_tile = self.get_trace(&down_from(trace_coords));

        // can be repaired with horizontal
        // if left or right is
        // if left or right is damaged/off the board -> false
        // if left or right doesn't connect -> false
        // if top or bottom connects -> false
        // otherwise -> true

        if up_tile_connects(up_tile) || down_tile_connects(down_tile) {
            return false;
        }

        return can_connect_to_right_tile(right_tile) && can_connect_to_left_tile(left_tile);
        // if !can_connect_to_right_tile(right_tile) || !can_connect_to_left_tile(left_tile) {
        //     return false;
        // }

        // return true;
    }

    // fn is_only_repairable_with_

    pub fn get_potential_repairs_for(&self, trace_coords: &(i32, i32)) -> HashSet<Trace> {
        let mut potential_repairs = HashSet::new();

        if self.is_repairable_with_horiz(trace_coords) {
            potential_repairs.insert(Trace::Horizontal);
        }
        if self.is_repairable_with_vert(trace_coords) {
            potential_repairs.insert(Trace::Vertical);
        }
        if self.is_repairable_with_rd(trace_coords) {
            potential_repairs.insert(Trace::RightDown);
        }
        if self.is_repairable_with_ld(trace_coords) {
            potential_repairs.insert(Trace::LeftDown);
        }
        if self.is_repairable_with_ru(trace_coords) {
            potential_repairs.insert(Trace::RightUp);
        }
        if self.is_repairable_with_lu(trace_coords) {
            potential_repairs.insert(Trace::LeftUp);
        }

        return potential_repairs;
    }
}

impl TryFrom<Vec<&str>> for Mainboard {
    type Error = ();

    fn try_from(input: Vec<&str>) -> Result<Self, Self::Error> {
        // unimplemented!()
        let mut traces = HashMap::new();
        let height = input.len();
        if height == 0 {
            return Err(());
        }
        let width = input[0].len();
        if width == 0 {
            return Err(());
        }

        let mut damaged_count = 0;
        for (row_idx, row) in input.iter().enumerate() {
            for (col_idx, c) in row.chars().enumerate() {
                let trace = Trace::try_from(c)?;
                if trace == Trace::Damaged {
                    damaged_count += 1;
                }
                traces.insert((row_idx as i32, col_idx as i32), trace);
            }
        }

        return Ok(Mainboard {
            traces,
            width: width as i32,
            height: height as i32,
            damaged_count,
        });
    }
}

impl Debug for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let banner = "=".repeat(self.width as usize);
        writeln!(f, "{}", banner)?;

        for line in 0..self.height {
            for col in 0..self.width {
                write!(
                    f,
                    "{}",
                    self.traces.get(&(line, col)).expect("no gaps in mainboard")
                )?;
            }
            writeln!(f, "")?;
        }
        writeln!(f, "{}", banner)?;
        return Ok(());
    }
}

fn up_from(coords: &(i32, i32)) -> (i32, i32) {
    return (coords.0 - 1, coords.1);
}

fn down_from(coords: &(i32, i32)) -> (i32, i32) {
    return (coords.0 + 1, coords.1);
}

fn left_from(coords: &(i32, i32)) -> (i32, i32) {
    return (coords.0, coords.1 - 1);
}

fn right_from(coords: &(i32, i32)) -> (i32, i32) {
    return (coords.0, coords.1 + 1);
}

fn left_tile_connects(left_tile: Option<&Trace>) -> bool {
    return match left_tile {
        Some(&Trace::RightDown) => true,
        Some(&Trace::RightUp) => true,
        Some(&Trace::Horizontal) => true,
        _ => false,
    };
}

fn right_tile_connects(right_tile: Option<&Trace>) -> bool {
    return match right_tile {
        Some(&Trace::LeftDown) => true,
        Some(&Trace::LeftUp) => true,
        Some(&Trace::Horizontal) => true,
        _ => false,
    };
}

fn up_tile_connects(up_tile: Option<&Trace>) -> bool {
    return match up_tile {
        Some(&Trace::LeftDown) => true,
        Some(&Trace::RightDown) => true,
        Some(&Trace::Vertical) => true,
        _ => false,
    };
}

fn down_tile_connects(down_tile: Option<&Trace>) -> bool {
    return match down_tile {
        Some(&Trace::LeftUp) => true,
        Some(&Trace::RightUp) => true,
        Some(&Trace::Vertical) => true,
        _ => false,
    };
}

fn can_connect_to_left_tile(left_tile: Option<&Trace>) -> bool {
    return match left_tile {
        Some(&Trace::RightDown) => true,
        Some(&Trace::RightUp) => true,
        Some(&Trace::Horizontal) => true,
        Some(&Trace::Damaged) => true,
        _ => false,
    };
}

fn can_connect_to_right_tile(right_tile: Option<&Trace>) -> bool {
    return match right_tile {
        Some(&Trace::LeftDown) => true,
        Some(&Trace::LeftUp) => true,
        Some(&Trace::Horizontal) => true,
        Some(&Trace::Damaged) => true,
        _ => false,
    };
}

fn can_connect_to_up_tile(up_tile: Option<&Trace>) -> bool {
    return match up_tile {
        Some(&Trace::LeftDown) => true,
        Some(&Trace::RightDown) => true,
        Some(&Trace::Vertical) => true,
        Some(&Trace::Damaged) => true,
        _ => false,
    };
}

fn can_connect_to_down_tile(down_tile: Option<&Trace>) -> bool {
    return match down_tile {
        Some(&Trace::LeftUp) => true,
        Some(&Trace::RightUp) => true,
        Some(&Trace::Vertical) => true,
        Some(&Trace::Damaged) => true,
        _ => false,
    };
}
