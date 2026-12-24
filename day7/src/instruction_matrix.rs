use std::collections::HashMap;

use crate::count_locations;
use crate::instruction::Instruction;
use crate::linalg::linear_equation::LinearSystem;
use crate::location::{self, Location};

pub fn build_matrix(instructions: &Vec<Instruction>) -> ([LinearSystem; 2], LocationMapping) {
    let n_locations = count_locations(&instructions);

    let mut x_matrix = vec![];
    let mut x_values = vec![];

    let mut y_matrix = vec![];
    let mut y_values = vec![];

    let mut location_mapping = LocationMapping::new();

    for instruction in instructions {
        let mut row = vec![0; n_locations];
        match instruction {
            Instruction::Absolute(location, coords) => {
                let loc_idx = location_mapping.get_idx(location);
                row[loc_idx] = 1;
                x_values.push(coords.x);
                y_values.push(coords.y);
            }
            Instruction::Relative(location_a, relative_coords, location_b) => {
                let loc_a_idx = location_mapping.get_idx(location_a);
                let loc_b_idx = location_mapping.get_idx(location_b);

                row[loc_a_idx] = 1;
                row[loc_b_idx] = -1;

                x_values.push(relative_coords.x);
                y_values.push(relative_coords.y);
            }
            Instruction::Between(centre_location, location_a, location_b) => {
                let centre_loc_idx = location_mapping.get_idx(centre_location);
                let loc_a_idx = location_mapping.get_idx(location_a);
                let loc_b_idx = location_mapping.get_idx(location_b);

                row[centre_loc_idx] = 2;
                row[loc_a_idx] = -1;
                row[loc_b_idx] = -1;

                x_values.push(0);
                y_values.push(0);
            }
            Instruction::InlineWith(_, _, _) => {
                panic!("this should never happen");
            }
        }

        x_matrix.push(row.clone());
        y_matrix.push(row);
    }

    return (
        [
            LinearSystem {
                matrix: x_matrix,
                values: x_values,
            },
            LinearSystem {
                matrix: y_matrix,
                values: y_values,
            },
        ],
        location_mapping,
    );
}

pub struct LocationMapping {
    locations: HashMap<Location, usize>,
}

impl LocationMapping {
    fn new() -> Self {
        return LocationMapping {
            locations: HashMap::new(),
        };
    }

    pub fn get(&self, location: &Location) -> Option<usize> {
        return self.locations.get(location).map(|v| *v);
    }

    fn get_idx(&mut self, location: &Location) -> usize {
        let n_locations = self.locations.len();

        return self
            .locations
            .entry(location.clone())
            .or_insert(n_locations)
            .clone();
    }
}
