use crate::location::Location;

pub fn min_non_zero_location_distance(
    locations_1: &Vec<Location>,
    locations_2: &Vec<Location>,
) -> Option<i32> {
    if locations_1.len() != locations_2.len() {
        return None;
    }

    return locations_1
        .iter()
        .enumerate()
        .map(|(idx, loc)| loc.distance(&locations_2[idx]))
        .filter(|v| v != &0)
        .min()
        .or(Some(0));
}

pub fn max_location_distance(
    locations_1: &Vec<Location>,
    locations_2: &Vec<Location>,
) -> Option<i32> {
    if locations_1.len() != locations_2.len() {
        return None;
    }

    return locations_1
        .iter()
        .enumerate()
        .map(|(idx, loc)| loc.distance(&locations_2[idx]))
        .max();
}
