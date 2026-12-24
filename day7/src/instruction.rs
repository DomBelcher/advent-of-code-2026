use std::{cmp::Ordering, vec};

use crate::coords::Coords;
use crate::instruction;
use crate::location::{self, Location};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Instruction {
    Absolute(Location, Coords),
    Relative(Location, Coords, Location),
    Between(Location, Location, Location),
    InlineWith(Location, Location, Location),
}

impl Instruction {
    pub fn new_relative(loc_a: Location, coords: Coords, loc_b: Location) -> Self {
        if loc_a.0.cmp(&loc_b.0) == Ordering::Greater {
            return Instruction::Relative(loc_a, coords, loc_b);
        }

        return Instruction::Relative(loc_b, -coords, loc_a);
    }

    fn new_between(centre_loc: Location, loc_a: Location, loc_b: Location) -> Self {
        if loc_a.0.cmp(&loc_b.0) == Ordering::Greater {
            return Instruction::Between(centre_loc, loc_a, loc_b);
        }
        return Instruction::Between(centre_loc, loc_b, loc_a);
    }

    pub fn replace_location(&mut self, to_replace: &Location, replacement: &Location) {
        if let Instruction::Relative(loc_a, _, loc_b) = self {
            if loc_a == to_replace {
                *loc_a = replacement.clone();
            }
            if loc_b == to_replace {
                *loc_b = replacement.clone();
            }
            return;
        }

        if let Instruction::Between(centre_loc, loc_a, loc_b) = self {
            if centre_loc == to_replace {
                *centre_loc = replacement.clone();
            }
            if loc_a == to_replace {
                *loc_a = replacement.clone();
            }
            if loc_b == to_replace {
                *loc_b = replacement.clone();
            }
            return;
        }

        if let Instruction::Absolute(loc, _) = self {
            if loc == to_replace {
                *loc = replacement.clone();
            }
            return;
        }

        if let Instruction::InlineWith(loc_a, centre_loc, loc_b) = self {
            if centre_loc == to_replace {
                *centre_loc = replacement.clone();
            }
            if loc_a == to_replace {
                *loc_a = replacement.clone();
            }
            if loc_b == to_replace {
                *loc_b = replacement.clone();
            }
            return;
        }
    }

    pub fn is_duplicate(&self, other: &Instruction) -> Option<(Location, Location)> {
        if let Some(locations) = self.is_duplicate_absolute(other) {
            return Some(locations);
        }
        if let Some(locations) = self.is_duplicate_relative(other) {
            return Some(locations);
        }
        if let Some(locations) = self.is_duplicate_between(other) {
            return Some(locations);
        }

        return None;
    }

    fn is_duplicate_absolute(&self, other: &Instruction) -> Option<(Location, Location)> {
        if let Instruction::Absolute(loc_a, coords_a) = self
            && let Instruction::Absolute(loc_b, coords_b) = other
        {
            if coords_a == coords_b {
                return Some((loc_a.clone(), loc_b.clone()));
            }
        }
        return None;
    }

    fn is_duplicate_relative(&self, other: &Instruction) -> Option<(Location, Location)> {
        if let Instruction::Relative(loc_a1, coords_a, loc_a2) = self
            && let Instruction::Relative(loc_b1, coords_b, loc_b2) = other
        {
            if coords_a == coords_b && loc_a2 == loc_b2 {
                return Some((loc_a1.clone(), loc_b1.clone()));
            }
            if coords_a == coords_b && loc_a1 == loc_b1 {
                return Some((loc_a2.clone(), loc_b2.clone()));
            }
        }
        return None;
    }

    fn is_duplicate_between(&self, other: &Instruction) -> Option<(Location, Location)> {
        if let Instruction::Between(loc_a1, loc_a2, loc_a3) = self
            && let Instruction::Between(loc_b1, loc_b2, loc_b3) = other
        {
            if loc_a1 == loc_b1 && loc_a2 == loc_b2 {
                return Some((loc_a3.clone(), loc_b3.clone()));
            }
            if loc_a1 == loc_b1 && loc_a3 == loc_b3 {
                return Some((loc_a2.clone(), loc_b2.clone()));
            }
            if loc_a2 == loc_b2 && loc_a3 == loc_b3 {
                return Some((loc_a1.clone(), loc_b1.clone()));
            }
        }
        return None;
    }

    pub fn location(&self) -> Location {
        return match self {
            Instruction::Absolute(location, _) => location.clone(),
            Instruction::Relative(location, _, _) => location.clone(),
            Instruction::Between(location, _, _) => location.clone(),
            Instruction::InlineWith(location, _, _) => location.clone(),
        };
    }

    pub fn locations(&self) -> Vec<Location> {
        return match self {
            Instruction::Absolute(location, _) => vec![location.clone()],
            Instruction::Relative(location_a, _, location_b) => {
                vec![location_a.clone(), location_b.clone()]
            }
            Instruction::Between(centre_loc, end_loc_a, end_loc_b) => {
                vec![centre_loc.clone(), end_loc_a.clone(), end_loc_b.clone()]
            }
            Instruction::InlineWith(end_loc_a, centre_loc, end_loc_b) => {
                vec![centre_loc.clone(), end_loc_a.clone(), end_loc_b.clone()]
            }
        };
    }

    pub fn invert_relative(&self) -> Option<Instruction> {
        // println!("Inverting: {:?}", self);
        return match self {
            Instruction::Relative(target_loc, relative_coords, source_loc) => Some(
                Instruction::Relative(source_loc.clone(), -relative_coords, target_loc.clone()),
            ),
            _ => None,
        };
    }

    pub fn calc_inlines(&self) -> Vec<Instruction> {
        return match self {
            Instruction::Between(location_central, location_a, location_b) => vec![
                Instruction::InlineWith(
                    location_a.clone(),
                    location_central.clone(),
                    location_b.clone(),
                ),
                Instruction::InlineWith(
                    location_b.clone(),
                    location_central.clone(),
                    location_a.clone(),
                ),
            ],
            _ => vec![],
        };
    }
}

impl TryFrom<&str> for Instruction {
    type Error = ();
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts = value.split_whitespace().collect::<Vec<&str>>();
        if parts.len() < 2 || parts[0] != parts[0].to_uppercase() || parts[1] != "is" {
            return Err(());
        }
        let location_id = parts[0];

        if parts[2] == "at" {
            return parse_absolute(&parts);
        }

        if parts[2] == "between" {
            return parse_between(&parts);
        }

        if parts.len() == 5 {
            return parse_relative(&parts);
        }

        return Err(());
    }
}

fn parse_relative(instruction_parts: &Vec<&str>) -> Result<Instruction, ()> {
    if instruction_parts.len() != 5 {
        return Err(());
    }

    if !is_uppercase(instruction_parts[0]) || !is_uppercase(instruction_parts[4]) {
        return Err(());
    }
    let location_id = instruction_parts[0];
    let a_id = instruction_parts[4];

    let location = Location::from(location_id);
    let location_a = Location::from(a_id);
    let coords = Coords::try_from(instruction_parts[2]);
    if coords.is_err() {
        return Err(());
    }

    return Ok(Instruction::Relative(
        location,
        coords.expect("is not error"),
        location_a,
    ));
}

fn parse_between(instruction_parts: &Vec<&str>) -> Result<Instruction, ()> {
    if instruction_parts.len() != 6 {
        return Err(());
    }
    let location_id = instruction_parts[0];
    if instruction_parts[2] != "between" || instruction_parts[4] != "and" {
        return Err(());
    }
    if !is_uppercase(instruction_parts[3]) || !is_uppercase(instruction_parts[5]) {
        return Err(());
    }

    let a_id = instruction_parts[3];
    let b_id = instruction_parts[5];

    let location = Location::from(location_id);
    let location_a = Location::from(a_id);
    let location_b = Location::from(b_id);
    return Ok(Instruction::Between(location, location_a, location_b));
}

fn parse_absolute(instruction_parts: &Vec<&str>) -> Result<Instruction, ()> {
    if instruction_parts.len() != 4 {
        return Err(());
    }

    let location_id = instruction_parts[0];
    let location = Location::from(location_id);
    let coords = Coords::try_from(instruction_parts[3]);
    if coords.is_err() {
        return Err(());
    }

    return Ok(Instruction::Absolute(
        location,
        coords.expect("is not error"),
    ));
}

fn is_uppercase(value: &str) -> bool {
    return value.to_uppercase() == value;
}

pub fn permute_instructions(instructions: &Vec<Instruction>) -> Vec<Instruction> {
    let mut new_instructions = vec![];

    for instruct in instructions {
        new_instructions.push(instruct.clone());

        if let Instruction::Relative(_, _, _) = instruct {
            instruct
                .invert_relative()
                .iter()
                .for_each(|invert_instruct| {
                    // println!("Relative instruction: {:?}", invert_instruct);
                    new_instructions.push(invert_instruct.clone());
                });
        }
        if let Instruction::Between(centre_loc, loc_a, loc_b) = instruct {
            new_instructions.push(Instruction::Between(
                centre_loc.clone(),
                loc_b.clone(),
                loc_a.clone(),
            ));

            instruct.calc_inlines().iter().for_each(|inline_instruct| {
                new_instructions.push(inline_instruct.clone());
            });
        }
    }

    return new_instructions;
}

#[cfg(test)]
mod test {
    use crate::instruction;

    use super::*;

    #[test]
    pub fn should_parse_absolute_instruction() {
        let instruction_text = "A is at 10606,13707";
        let parts = instruction_text.split_whitespace().collect::<Vec<_>>();
        let instruction = parse_absolute(&parts).expect("Should parse correctly");

        assert_eq!(
            instruction,
            Instruction::Absolute(Location::from("A"), Coords::new(10606, 13707))
        );
    }

    #[test]
    pub fn should_parse_relative_instruction() {
        let instruction_text = "B is +17,-161 from A";
        let parts = instruction_text.split_whitespace().collect::<Vec<_>>();
        let instruction = parse_relative(&parts).expect("Should parse correctly");

        assert_eq!(
            instruction,
            Instruction::Relative(
                Location::from("B"),
                Coords::new(17, -161),
                Location::from("A")
            )
        );
    }

    #[test]
    pub fn should_parse_between_instruction() {
        let instruction_text = "D is between E and B";
        let parts = instruction_text.split_whitespace().collect::<Vec<_>>();
        let instruction = parse_between(&parts).expect("Should parse correctly");

        assert_eq!(
            instruction,
            Instruction::Between(
                Location::from("D"),
                Location::from("E"),
                Location::from("B")
            )
        );
    }
}
