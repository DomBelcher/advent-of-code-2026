use crate::{coords::Coords, direction::Direction, tile::Tile};

pub struct Room {
    pub room_id: char,
    pub recursive_deployment: Vec<Vec<char>>,
    pub mundane_deployment: Vec<Vec<Tile>>,
    pub size: i32,
}

impl Room {
    pub fn get_tile(&self, coords: &Coords) -> Option<&Tile> {
        if coords.x < 0 || coords.x >= self.size || coords.y < 0 || coords.y >= self.size {
            return None;
        }

        return Some(&self.mundane_deployment[coords.x as usize][coords.y as usize]);
    }

    pub fn get_recursive_room(&self, coords: &Coords) -> Option<char> {
        if coords.x < 0 || coords.x >= self.size || coords.y < 0 || coords.y >= self.size {
            return None;
        }
        return Some(self.recursive_deployment[coords.x as usize][coords.y as usize]);
    }

    pub fn n_doors(&self, recursion_depth: usize) -> i32 {
        if recursion_depth == 0 {
            return 1;
        } else if recursion_depth == 1 {
            return self.size;
        }
        return self.size.pow(recursion_depth as u32);
    }

    pub fn get_door_coords(
        &self,
        recursion_depth: usize,
        direction: &Direction,
        door_idx: i32,
    ) -> Option<Coords> {
        let n_doors = self.n_doors(recursion_depth);
        if door_idx >= n_doors {
            return None;
        }

        return None;
    }

    pub fn get_coords_in_dir(&self, direction: &Direction) -> Vec<Coords> {
        let mut coords = vec![];
        let (start_coords, increment) = match direction {
            Direction::Up => (Coords::new(0, 0), Direction::Right),
            Direction::Down => (Coords::new(self.size - 1, 0), Direction::Right),
            Direction::Left => (Coords::new(0, 0), Direction::Down),
            Direction::Right => (Coords::new(0, self.size - 1), Direction::Down),
        };
        let mut current_coords = start_coords;
        while let Some(_) = self.get_recursive_room(&current_coords) {
            coords.push(current_coords.clone());
            current_coords = current_coords.step(&increment);
        }
        return coords;
    }

    pub fn get_rooms_in_dir(&self, direction: &Direction) -> Vec<char> {
        let mut tiles = vec![];
        let (start_coords, increment) = match direction {
            Direction::Up => (Coords::new(0, 0), Direction::Right),
            Direction::Down => (Coords::new(self.size - 1, 0), Direction::Right),
            Direction::Left => (Coords::new(0, 0), Direction::Down),
            Direction::Right => (Coords::new(0, self.size - 1), Direction::Down),
        };
        let mut current_coords = start_coords;

        while let Some(current_tile) = self.get_recursive_room(&current_coords) {
            tiles.push(current_tile);
            current_coords = current_coords.step(&increment);
        }
        return tiles;
    }
}

impl TryFrom<&Vec<&str>> for Room {
    type Error = ();

    fn try_from(room_data: &Vec<&str>) -> Result<Self, Self::Error> {
        // println!("attempting to build room from data");
        // println!("{:?}", room_data);
        if room_data.len() == 0 {
            return Err(());
        }
        if !room_data[0].starts_with("Room \"")
            || !room_data[0].ends_with("\":")
            || room_data[0].len() != 9
        {
            println!("Bad header: {}", room_data[0]);
            return Err(());
        }
        let room_id = room_data[0]
            .chars()
            .skip(6)
            .next()
            .expect("Already checked for length == 9");

        if room_data[1] != "" {
            println!("Expected blank line 2, got: {}", room_data[1]);
            return Err(());
        }

        let mut input_mode = "recursive";
        let mut line_idx = 2;
        let mut recursive_size = 0;
        let mut recursive_deployment: Vec<Vec<char>> = vec![];
        let expected_size = room_data[2].len();

        while input_mode == "recursive" {
            if room_data[line_idx] == "" {
                input_mode = "mundane";
                // line_idx += 1;
                continue;
            }

            if room_data[line_idx].len() != expected_size {
                println!(
                    "Recursive size width is wrong. Expected {}, got {}",
                    expected_size,
                    room_data[line_idx].len()
                );
                return Err(());
            }

            recursive_size += 1;
            recursive_deployment.push(room_data[line_idx].chars().collect());

            line_idx += 1;
        }

        if expected_size != recursive_size {
            println!(
                "Recursive size length is wrong. Expected {}, got {}",
                expected_size, recursive_size
            );
            return Err(());
        }

        // if room_data[line_idx] != "" {

        //         println!(
        //             "Expected recursive ",
        //             expected_size,
        //             room_data[line_idx].len()
        //         );
        //     return Err(());
        // }
        line_idx += 1;

        let mut mundane_size = 0;
        let mut mundane_deployment: Vec<Vec<Tile>> = vec![];
        let expected_size = room_data[line_idx].len();

        while input_mode == "mundane" {
            if line_idx == room_data.len() || room_data[line_idx] == "" {
                input_mode = "done";
                // line_idx += 1;
                continue;
            }

            if room_data[line_idx].len() != expected_size {
                println!(
                    "Mundane size width is wrong. Expected {}, got {}",
                    expected_size,
                    room_data[line_idx].len()
                );
                return Err(());
            }

            mundane_size += 1;
            mundane_deployment.push(
                room_data[line_idx]
                    .chars()
                    .map(|c| Tile::try_from(c))
                    .collect::<Result<Vec<Tile>, ()>>()?,
            );

            line_idx += 1;
        }

        if expected_size != mundane_size {
            println!(
                "Mundane size length is wrong. Expected {}, got {}",
                expected_size, mundane_size
            );
            return Err(());
        }

        // println!("parsed room: {}", room_id);
        // println!("{:?}", recursive_deployment);
        // println!("{:?}", mundane_deployment);

        return Ok(Room {
            room_id,
            recursive_deployment,
            mundane_deployment,
            size: expected_size as i32,
        });
    }
}
