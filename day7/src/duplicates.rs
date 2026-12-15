use std::collections::{HashMap, HashSet};

use crate::instruction::Location;

pub struct Duplicates {
    duplicates: HashMap<Location, HashSet<Location>>,
}

impl Duplicates {
    pub fn new() -> Duplicates {
        return Duplicates {
            duplicates: HashMap::new(),
        };
    }

    pub fn register(&mut self, duplicate_pair: &(Location, Location)) {
        if duplicate_pair.0 == duplicate_pair.1 {
            return;
        }

        unsafe {
            let has_loc_a_set = self.duplicates.contains_key(&duplicate_pair.0);
            let has_loc_b_set = self.duplicates.contains_key(&duplicate_pair.1);

            if !has_loc_a_set && !has_loc_b_set {
                let mut set = HashSet::new();
                set.insert(duplicate_pair.0.clone());
                set.insert(duplicate_pair.1.clone());
                self.duplicates.insert(duplicate_pair.0.clone(), set);
                return;
            }

            if has_loc_a_set && has_loc_b_set {
                let retain_set = self
                    .duplicates
                    .get_mut(&duplicate_pair.0)
                    .expect("Map contains key");

                let remove_set = self
                    .duplicates
                    .get(&duplicate_pair.1)
                    .expect("Map contains key");

                remove_set.drain().for_each(|location| {
                    retain_set.insert(location);
                });

                return;
            }

            if has_loc_a_set.is_some() {
                self.duplicates.g.insert(duplicate_pair.1.clone());
                return;
            }

            if loc_b_set.is_some() {
                loc_b_set.expect("Is some").insert(duplicate_pair.0.clone());
                return;
            }
        }
    }
}
