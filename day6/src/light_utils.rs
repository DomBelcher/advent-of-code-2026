use std::collections::{HashMap, HashSet};

pub fn find_distance_between(
    light_1: i32,
    light_2: i32,
    light_connections: &HashMap<i32, HashSet<i32>>,
) -> usize {
    let mut visited = HashSet::new();
    let mut open = HashSet::from([light_1]);

    let mut distance = 0;
    'outer: loop {
        let mut new_open = HashSet::new();
        for current in open {
            if current == light_2 {
                break 'outer;
            }
            visited.insert(current);
            new_open.extend(
                light_connections
                    .get(&current)
                    .expect("Should have connections")
                    .iter()
                    .map(|id| *id)
                    .filter(|id| !visited.contains(id)),
            );
        }
        open = new_open;
        distance += 1;
    }
    return distance;
}
