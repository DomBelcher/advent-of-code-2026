struct Grid {
    by_coords: HashMap<(i32, i32), i32>,
    by_id: HashMap<i32, (i32, i32)>,
}

impl Grid {
    fn new() -> Self {
        return Self {
            by_coords: HashMap::new(),
            by_id: HashMap::new(),
        };
    }

    fn len(&self) -> usize {
        return self.by_coords.len();
    }

    fn contains_id(&self, id: &i32) -> bool {
        return self.by_id.contains_key(id);
    }

    fn contains_coords(&self, coords: &(i32, i32)) -> bool {
        return self.by_coords.contains_key(coords);
    }

    fn get_by_coords(&self, coords: (i32, i32)) -> Option<i32> {
        return self.by_coords.get(&coords).map(|v| *v);
    }

    fn get_by_id(&self, id: i32) -> Option<(i32, i32)> {
        return self.by_id.get(&id).map(|v| *v);
    }

    fn insert(&mut self, id: i32, coords: (i32, i32)) -> bool {
        if self.by_coords.contains_key(&coords) || self.by_id.contains_key(&id) {
            return false;
        }
        self.by_coords.insert(coords, id);
        self.by_id.insert(id, coords);

        return true;
    }
}

fn build_grid(light_connections: &HashMap<i32, HashSet<i32>>) {
    let n_lights = light_connections.len();
    let corners = find_corners(light_connections);

    let mut current = corners[0];

    let mut grid = Grid::new();
    grid.insert(current, (0, 0));
    while grid.len() < n_lights {
        let adjacent_lights = light_connections
            .get(&current)
            .expect("All lights have connections");

        // let

        for adjacent_id in adjacent_lights {
            if grid.contains_id(adjacent_id) {
                continue;
            }
        }
    }
}
