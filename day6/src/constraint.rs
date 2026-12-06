use core::panic;
use std::collections::HashSet;

#[derive(Clone, Debug, Hash, Eq)]
pub struct Constraint {
    pub light_id: i32,
    pub coords: (i32, i32),
}

impl PartialEq for Constraint {
    fn eq(&self, other: &Self) -> bool {
        return self.light_id == other.light_id;
    }
}

// impl Eq for Constraint {

// }

pub fn remove_duplicates(constraints: &Vec<Constraint>) -> Vec<Constraint> {
    let n_constrained_lights = constraints
        .iter()
        .map(|c| c.light_id)
        .collect::<HashSet<i32>>()
        .len();
    let constraints_set = constraints
        .clone()
        .into_iter()
        .collect::<HashSet<Constraint>>();
    if constraints_set.len() != n_constrained_lights {
        panic!("Invalid constraint combination");
    }
    return constraints_set.into_iter().collect();
}
