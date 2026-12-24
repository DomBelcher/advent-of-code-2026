use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

use crate::tile::Tile;

const CORNER_TILES: [Tile; 4] = [Tile::RightDown, Tile::LeftDown, Tile::RightUp, Tile::LeftUp];

#[derive(Clone)]
pub struct Mainboard {
    pub tiles: HashMap<(i32, i32), Tile>,
    pub width: i32,
    pub height: i32,
    pub damaged_count: usize,
}

#[allow(unused)]
impl Mainboard {
    pub fn is_damaged(&self, coords: &(i32, i32)) -> bool {
        return match self.tiles.get(coords) {
            Some(&Tile::Damaged) => true,
            _ => false,
        };
    }

    pub fn get_tile(&self, coords: &(i32, i32)) -> Option<&Tile> {
        return self.tiles.get(coords);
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
            total += tile_cost.expect("is some") as i64 * position_cost(tile_coords);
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
            self.tiles.entry(*corner_coord).and_modify(|corner_tile| {
                if *corner_tile == Tile::Damaged {
                    *corner_tile = CORNER_TILES[idx].clone();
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

        for (tile_coords, tile) in self.tiles.iter() {
            if tile != &Tile::Damaged {
                continue;
            }
            let repaired = self.repair_tile(tile_coords);
            if repaired.is_some() {
                repairs.push((*tile_coords, repaired.expect("valid repair").clone()));
                // *Tile = ;
            }
        }

        let n_repairs = repairs.len();
        for (repair_coords, repaired_tile) in repairs {
            self.apply_repair(repair_coords, repaired_tile);
        }
        return n_repairs;
    }

    // pub fn build_potential_tile_map(&self) -> Option<HashMap<(i32, i32), HashSet<Tile>>> {
    //     let mut possible_tile_map = HashMap::<(i32, i32), HashSet<Tile>>::new();
    //     self.tiles.iter().for_each(|(tile_coords, Tile)| {
    //         if Tile != &Tile::Damaged {
    //             return;
    //         }
    //         possible_tile_map.insert(*tile_coords, self.get_potential_repairs_for(tile_coords));
    //     });

    //     let is_impossible = possible_tile_map
    //         .iter()
    //         .find(|(coords, possible_repairs)| {
    //             possible_repairs.len() == 0 && self.get_tile(coords) == Some(&Tile::Damaged)
    //         });
    //     // .is_some();
    //     if is_impossible.is_some() {
    //         //     println!("Conflict: {:?}", is_impossible);
    //         return None;
    //     }

    //     return Some(possible_tile_map);
    // }

    // pub fn repair(&mut self, depth: usize) -> bool {
    //     // println!("Depth: {}", depth);
    //     let possible_tile_map = self.build_potential_tile_map();
    //     if possible_tile_map.is_none() {
    //         return false;
    //     }
    //     let mut possible_tile_map = possible_tile_map.expect("is some");

    //     self.apply_unique_possible_repairs(&mut possible_tile_map);

    //     let mut solution = None;
    //     let min_possibilities = possible_tile_map
    //         .iter()
    //         .map(|(_, possible_repairs)| possible_repairs.len())
    //         .min();

    //     for (coords, possible_repairs) in possible_tile_map.iter_mut() {
    //         if Some(possible_repairs.len()) != min_possibilities {
    //             continue;
    //         }

    //         possible_repairs.retain(|possible_repair: &Tile| {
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

    //     self.apply_unique_possible_repairs(&mut possible_tile_map);

    //     return true;
    // }

    // pub fn apply_unique_possible_repairs(
    //     &mut self,
    //     possible_tile_map: &mut HashMap<(i32, i32), HashSet<Tile>>,
    // ) {
    //     possible_tile_map.retain(|coords, possible_repairs| {
    //         if possible_repairs.len() == 1 {
    //             self.apply_repair(*coords, possible_repairs.iter().next().unwrap().clone());
    //             return false;
    //         }
    //         return true;
    //     });
    // }

    pub fn apply_repair(&mut self, repair_coords: (i32, i32), repaired_tile: Tile) {
        if self.get_tile(&repair_coords) != Some(&Tile::Damaged) {
            return;
        }
        self.damaged_count -= 1;
        self.tiles.insert(repair_coords, repaired_tile);
    }

    pub fn repair_tile(&self, tile_coords: &(i32, i32)) -> Option<Tile> {
        if self.get_tile(tile_coords) != Some(&Tile::Damaged) {
            return None;
        }
        if self.is_repairable_with_ld(tile_coords) {
            return Some(Tile::LeftDown);
        }
        if self.is_repairable_with_rd(tile_coords) {
            return Some(Tile::RightDown);
        }
        if self.is_repairable_with_lu(tile_coords) {
            return Some(Tile::LeftUp);
        }
        if self.is_repairable_with_ru(tile_coords) {
            return Some(Tile::RightUp);
        }
        if self.is_repairable_with_vert(tile_coords) {
            return Some(Tile::Vertical);
        }
        if self.is_repairable_with_horiz(tile_coords) {
            return Some(Tile::Horizontal);
        }

        return None;
    }

    fn is_repairable_with_ru(&self, tile_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_tile(&right_from(tile_coords));
        let left_tile = self.get_tile(&left_from(tile_coords));
        let up_tile = self.get_tile(&&up_from(tile_coords));
        let down_tile = self.get_tile(&down_from(tile_coords));

        if left_tile_connects(left_tile) || down_tile_connects(down_tile) {
            return false;
        }
        return can_connect_to_right_tile(right_tile) && can_connect_to_up_tile(up_tile);
        if !right_tile_connects(right_tile) || !up_tile_connects(up_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_rd(&self, tile_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_tile(&right_from(tile_coords));
        let left_tile = self.get_tile(&left_from(tile_coords));
        let up_tile = self.get_tile(&&up_from(tile_coords));
        let down_tile = self.get_tile(&down_from(tile_coords));

        if left_tile_connects(left_tile) || up_tile_connects(up_tile) {
            return false;
        }
        return can_connect_to_right_tile(right_tile) && can_connect_to_down_tile(down_tile);
        if !right_tile_connects(right_tile) || !down_tile_connects(down_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_lu(&self, tile_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_tile(&right_from(tile_coords));
        let left_tile = self.get_tile(&left_from(tile_coords));
        let up_tile = self.get_tile(&&up_from(tile_coords));
        let down_tile = self.get_tile(&down_from(tile_coords));

        if right_tile_connects(right_tile) || down_tile_connects(down_tile) {
            return false;
        }
        return can_connect_to_left_tile(left_tile) && can_connect_to_up_tile(up_tile);
        if !left_tile_connects(left_tile) || !up_tile_connects(up_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_ld(&self, tile_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_tile(&right_from(tile_coords));
        let left_tile = self.get_tile(&left_from(tile_coords));
        let up_tile = self.get_tile(&up_from(tile_coords));
        let down_tile = self.get_tile(&down_from(tile_coords));

        if right_tile_connects(right_tile) || up_tile_connects(up_tile) {
            return false;
        }
        return can_connect_to_left_tile(left_tile) && can_connect_to_down_tile(down_tile);
        if !left_tile_connects(left_tile) || !down_tile_connects(down_tile) {
            return false;
        }
        return true;
    }

    fn is_repairable_with_vert(&self, tile_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_tile(&right_from(tile_coords));
        let left_tile = self.get_tile(&left_from(tile_coords));
        let up_tile = self.get_tile(&&up_from(tile_coords));
        let down_tile = self.get_tile(&down_from(tile_coords));

        if right_tile_connects(right_tile) || left_tile_connects(left_tile) {
            return false;
        }
        return can_connect_to_up_tile(up_tile) && can_connect_to_down_tile(down_tile);

        if !up_tile_connects(up_tile) || !down_tile_connects(down_tile) {
            return false;
        }

        return true;
    }

    fn is_repairable_with_horiz(&self, tile_coords: &(i32, i32)) -> bool {
        let right_tile = self.get_tile(&right_from(tile_coords));
        let left_tile = self.get_tile(&left_from(tile_coords));
        let up_tile = self.get_tile(&&up_from(tile_coords));
        let down_tile = self.get_tile(&down_from(tile_coords));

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

    pub fn get_potential_repairs_for(&self, tile_coords: &(i32, i32)) -> HashSet<Tile> {
        let mut potential_repairs = HashSet::new();

        if self.is_repairable_with_horiz(tile_coords) {
            potential_repairs.insert(Tile::Horizontal);
        }
        if self.is_repairable_with_vert(tile_coords) {
            potential_repairs.insert(Tile::Vertical);
        }
        if self.is_repairable_with_rd(tile_coords) {
            potential_repairs.insert(Tile::RightDown);
        }
        if self.is_repairable_with_ld(tile_coords) {
            potential_repairs.insert(Tile::LeftDown);
        }
        if self.is_repairable_with_ru(tile_coords) {
            potential_repairs.insert(Tile::RightUp);
        }
        if self.is_repairable_with_lu(tile_coords) {
            potential_repairs.insert(Tile::LeftUp);
        }

        return potential_repairs;
    }
}

impl TryFrom<Vec<&str>> for Mainboard {
    type Error = ();

    fn try_from(input: Vec<&str>) -> Result<Self, Self::Error> {
        // unimplemented!()
        let mut tiles = HashMap::new();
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
                let tile = Tile::try_from(c)?;
                if tile == Tile::Damaged {
                    damaged_count += 1;
                }
                tiles.insert((row_idx as i32, col_idx as i32), tile);
            }
        }

        return Ok(Mainboard {
            tiles,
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
                    self.tiles.get(&(line, col)).expect("no gaps in mainboard")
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

fn left_tile_connects(left_tile: Option<&Tile>) -> bool {
    return match left_tile {
        Some(&Tile::RightDown) => true,
        Some(&Tile::RightUp) => true,
        Some(&Tile::Horizontal) => true,
        _ => false,
    };
}

fn right_tile_connects(right_tile: Option<&Tile>) -> bool {
    return match right_tile {
        Some(&Tile::LeftDown) => true,
        Some(&Tile::LeftUp) => true,
        Some(&Tile::Horizontal) => true,
        _ => false,
    };
}

fn up_tile_connects(up_tile: Option<&Tile>) -> bool {
    return match up_tile {
        Some(&Tile::LeftDown) => true,
        Some(&Tile::RightDown) => true,
        Some(&Tile::Vertical) => true,
        _ => false,
    };
}

fn down_tile_connects(down_tile: Option<&Tile>) -> bool {
    return match down_tile {
        Some(&Tile::LeftUp) => true,
        Some(&Tile::RightUp) => true,
        Some(&Tile::Vertical) => true,
        _ => false,
    };
}

fn can_connect_to_left_tile(left_tile: Option<&Tile>) -> bool {
    return match left_tile {
        Some(&Tile::RightDown) => true,
        Some(&Tile::RightUp) => true,
        Some(&Tile::Horizontal) => true,
        Some(&Tile::Damaged) => true,
        _ => false,
    };
}

fn can_connect_to_right_tile(right_tile: Option<&Tile>) -> bool {
    return match right_tile {
        Some(&Tile::LeftDown) => true,
        Some(&Tile::LeftUp) => true,
        Some(&Tile::Horizontal) => true,
        Some(&Tile::Damaged) => true,
        _ => false,
    };
}

fn can_connect_to_up_tile(up_tile: Option<&Tile>) -> bool {
    return match up_tile {
        Some(&Tile::LeftDown) => true,
        Some(&Tile::RightDown) => true,
        Some(&Tile::Vertical) => true,
        Some(&Tile::Damaged) => true,
        _ => false,
    };
}

fn can_connect_to_down_tile(down_tile: Option<&Tile>) -> bool {
    return match down_tile {
        Some(&Tile::LeftUp) => true,
        Some(&Tile::RightUp) => true,
        Some(&Tile::Vertical) => true,
        Some(&Tile::Damaged) => true,
        _ => false,
    };
}
