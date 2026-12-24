mod a_star;
mod direction;
mod grid_location;
mod path;
mod room;
mod room_mode;
mod tile;

use std::{collections::HashMap, fs};

use room::Room;

use crate::a_star::a_star_room_mundane;

const FILENAME: &str = "./input/test.txt";

const WORKSHOP_ROOM: char = 'T';

fn main() {
    let rooms = parse_input(FILENAME).expect("Should parse correctly");
    println!("There are {} rooms", rooms.len());

    let mut room_paths = HashMap::new();

    for room in rooms.iter() {
        println!("Room {}", room.room_id);
        let mundane_paths = a_star_room_mundane(&room.mundane_deployment);
        println!("{:?}", mundane_paths);
        room_paths.insert(room.room_id, mundane_paths);
    }
}

fn parse_input(filename: &str) -> Result<Vec<Room>, ()> {
    let mut rooms = vec![];

    let mut room_data = vec![];
    let file_data = fs::read_to_string(filename).map_err(|_| ())?;
    for line in file_data.lines() {
        if line.starts_with("Room ") && room_data.len() > 0 {
            rooms.push(Room::try_from(&room_data)?);
            room_data = vec![];
        }
        room_data.push(line)
    }
    rooms.push(Room::try_from(&room_data)?);
    return Ok(rooms);
}
