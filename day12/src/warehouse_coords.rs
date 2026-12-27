use crate::{coords::Coords, direction::Direction, path::PathTerminus, room};
use std::fmt::Debug;

#[derive(PartialEq, Eq, Hash, Clone)]
pub struct WarehouseCoords {
    pub room_coords: Coords,
    pub direction: Direction,
    pub door_idx: i64,
}

impl WarehouseCoords {
    pub fn from_terminus(terminus: &PathTerminus, room_coords: Coords) -> Self {
        return WarehouseCoords {
            room_coords,
            direction: terminus.direction.clone(),
            door_idx: terminus.door_idx,
        };
    }

    pub fn as_terminus(&self) -> PathTerminus {
        return PathTerminus {
            direction: self.direction.clone(),
            door_idx: self.door_idx,
        };
    }

    pub fn as_warehouse_terminus(&self, room_size: i64, recursion_depth: usize) -> PathTerminus {
        return PathTerminus {
            direction: self.direction.clone(),
            door_idx: self.room_coords.normal_to(&self.direction)
                * room_size.pow(recursion_depth as u32)
                + self.door_idx,
        };
    }

    pub fn at_edge(
        start_dir: Direction,
        room_idx: i64,
        start_door_idx: i64,
        room_size: i64,
    ) -> WarehouseCoords {
        let room_coords = start_dir.get_edge_loc(room_size, room_idx);
        return WarehouseCoords {
            room_coords,
            direction: start_dir,
            door_idx: start_door_idx,
        };
    }

    pub fn move_room(&self, warehouse_size: i64) -> Option<WarehouseCoords> {
        let next_room_coords = self.room_coords.step(&self.direction);
        if next_room_coords.x < 0
            || next_room_coords.x >= warehouse_size
            || next_room_coords.y < 0
            || next_room_coords.y >= warehouse_size
        {
            return None;
        }

        return Some(WarehouseCoords {
            room_coords: next_room_coords,
            direction: self.direction.opposite(),
            door_idx: self.door_idx,
        });
    }

    pub fn other_room_doors(&self, n_doors: i64) -> Vec<WarehouseCoords> {
        let mut doors = vec![];

        for other_direction in self.direction.others() {
            for door_idx in 0..n_doors {
                doors.push(WarehouseCoords {
                    room_coords: self.room_coords.clone(),
                    direction: other_direction.clone(),
                    door_idx,
                })
            }
        }

        for door_idx in 0..n_doors {
            if door_idx == self.door_idx {
                continue;
            }
            doors.push(WarehouseCoords {
                room_coords: self.room_coords.clone(),
                direction: self.direction.clone(),
                door_idx,
            })
        }

        return doors;
    }

    pub fn edge_door_idx(&self, doors_per_room: i64) -> i64 {
        let v = self.room_coords.normal_to(&self.direction) * doors_per_room + self.door_idx;
        // println!(
        //     "Edge door at {:?}, doors per room {}: {}",
        //     self, doors_per_room, v
        // );
        return v;
    }

    pub fn to_terminus(&self) -> PathTerminus {
        return PathTerminus {
            direction: self.direction.clone(),
            door_idx: self.door_idx,
        };
    }
}

impl Debug for WarehouseCoords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {}-{}",
            self.room_coords, self.direction, self.door_idx
        )
    }
}
