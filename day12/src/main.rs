mod a_star;
mod room;
mod room_mode;
mod tile;

use std::fs;

use room::Room;

const FILENAME: &str = "./input/test.txt";

const WORKSHOP_ROOM: char = 'T';

fn main() {
    let rooms = parse_input(FILENAME).expect("Should parse correctly");
    println!("There are {} rooms", rooms.len());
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
