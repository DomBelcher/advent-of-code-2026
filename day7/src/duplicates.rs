use std::collections::{HashMap, HashSet};

use crate::instruction::Instruction;
use crate::location::Location;

pub struct Duplicates {
    deduplication_mapping: HashMap<Location, HashSet<Location>>,
    duplicated_vals: HashSet<Location>,
}

impl Duplicates {
    pub fn get_mapping(&self) -> &HashMap<Location, HashSet<Location>> {
        return &self.deduplication_mapping;
    }

    pub fn new() -> Duplicates {
        return Duplicates {
            deduplication_mapping: HashMap::new(),
            duplicated_vals: HashSet::new(),
        };
    }

    pub fn register(&mut self, duplicate_pair: (Location, Location)) {
        if duplicate_pair.0 == duplicate_pair.1 {
            return;
        }

        let has_loc_a = self.duplicated_vals.contains(&duplicate_pair.0);
        let has_loc_b = self.duplicated_vals.contains(&duplicate_pair.1);

        if !has_loc_a && !has_loc_b {
            let mut set = HashSet::new();
            set.insert(duplicate_pair.0.clone());
            set.insert(duplicate_pair.1.clone());
            self.deduplication_mapping
                .insert(duplicate_pair.0.clone(), set);

            self.duplicated_vals.insert(duplicate_pair.0);
            self.duplicated_vals.insert(duplicate_pair.1);

            println!("Verifying uniqueness after !!");
            self.verify_uniquenes();
            return;
        }

        if has_loc_a && has_loc_b {
            let a_dedup = self
                .find_replacement_key(&duplicate_pair.0)
                .expect("Is some");
            let b_dedup = self
                .find_replacement_key(&duplicate_pair.1)
                .expect("Is some");

            let mut retain_set: HashSet<Location> = self
                .deduplication_mapping
                .remove(&a_dedup)
                .expect("Is some");
            let remove_set = self.deduplication_mapping.remove(&b_dedup);
            remove_set.unwrap_or(HashSet::new()).iter().for_each(|loc| {
                retain_set.insert(loc.clone());
            });
            retain_set.insert(a_dedup);
            retain_set.insert(b_dedup);
            // .expect("Is some");

            retain_set.insert(duplicate_pair.0.clone());
            retain_set.insert(duplicate_pair.1.clone());
            self.deduplication_mapping
                .insert(duplicate_pair.0, retain_set);

            // let drain = self
            //     .duplicates
            //     .get_mut(&duplicate_pair.1)
            //     .expect("Is some")
            //     .drain()
            //     .collect::<Vec<_>>();

            // let retain_set = self
            //     .duplicates
            //     .get_mut(&duplicate_pair.0)
            //     .expect("Map contains key");

            // drain.into_iter().for_each(|location| {
            //     retain_set.insert(location);
            // });
            // retain_set.insert(duplicate_pair.1.clone());

            // self.duplicates.remove(&duplicate_pair.1);

            println!("Verifying uniqueness after ++");
            self.verify_uniquenes();
            return;
        }

        if has_loc_a {
            let a_dedup = self
                .find_replacement_key(&duplicate_pair.0)
                .expect("Is some");

            let set = self
                .deduplication_mapping
                .get_mut(&a_dedup)
                .expect("Map contains key");

            set.insert(duplicate_pair.0);
            set.insert(duplicate_pair.1.clone());
            self.duplicated_vals.insert(duplicate_pair.1);

            println!("Verifying uniqueness after +!");
            self.verify_uniquenes();
            return;
        }

        if has_loc_b {
            let b_dedup = self
                .find_replacement_key(&duplicate_pair.1)
                .expect("Is some");

            let set = self
                .deduplication_mapping
                .get_mut(&b_dedup)
                .expect("Map contains key");

            set.insert(duplicate_pair.0.clone());
            set.insert(duplicate_pair.1);

            self.duplicated_vals.insert(duplicate_pair.0);
            println!("Verifying uniqueness after !+");
            self.verify_uniquenes();
            return;
        }
    }

    // this is terribly inefficient but whatever
    pub fn find_replacement_key(&self, to_replace: &Location) -> Option<Location> {
        println!("Finding replacement for {:?}", to_replace);
        if self.deduplication_mapping.contains_key(to_replace) {
            println!("Found replacement for {:?} : {:?}", to_replace, to_replace);
            return Some(to_replace.clone());
        }

        for (key, duplicate_keys) in self.get_mapping().iter() {
            if duplicate_keys.contains(to_replace) {
                println!("Found replacement for {:?} : {:?}", to_replace, key);
                return Some(key.clone());
            }
        }

        println!("Found no replacement for {:?}", to_replace);
        return None;
    }

    pub fn len(&self) -> usize {
        return self.deduplication_mapping.len();
    }

    pub fn size(&self) -> usize {
        return self.duplicated_vals.len();
    }

    pub fn verify_uniquenes(&self) -> bool {
        let mut unique_set = HashSet::new();

        for set in self.deduplication_mapping.values() {
            for location in set {
                if unique_set.contains(location) {
                    println!("Location {:?} already exists in another set", location);
                    return false;
                }
                unique_set.insert(location.clone());
            }
        }

        return true;
    }
}

pub fn calculate_duplicates(instructions: &Vec<Instruction>) -> Duplicates {
    let mut duplicates = Duplicates::new();

    for i_idx in 0..instructions.len() {
        for j_idx in (i_idx + 1)..instructions.len() {
            if let Some(dups) = instructions[i_idx].is_duplicate(&instructions[j_idx]) {
                // println!(
                //     "Instruction {:?} is dupe of {:?}",
                //     instructions[i_idx], instructions[j_idx]
                // );
                // println!("Duplicate locations: {:?} | {:?}", dups.0, dups.1);
                duplicates.register(dups);
            }
        }
    }
    return duplicates;
}
