use std::{collections::HashMap, fs};

const FILENAME: &str = "./input/input.txt";
const N: usize = 3;

fn main() {
    let ids = parse_input(FILENAME);
    let id_counts = count_ids(&ids);
    let top_n = max_n(&id_counts, N);
    println!("{:?}", top_n);
    let product = top_n.iter().fold(1, |acc, (id, _count)| acc * id);
    println!("Part 1: {}", product);

    let bottom_n = min_n(&id_counts, N);
    let product_2 = bottom_n.iter().fold(1, |acc, (id, _count)| acc * id);
    println!("Part 2: {}", product_2);
}

fn parse_input(filename: &str) -> Vec<i32> {
    return fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|id_as_str| i32::from_str_radix(id_as_str, 10).unwrap())
        .collect();
}

fn count_ids(ids: &Vec<i32>) -> HashMap<i32, usize> {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    ids.iter().for_each(|id| {
        counts
            .entry(*id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    });
    return counts;
}

// for n=3 sorting is obviously terrible, and double sorting for min/max 3 is worse
// but the list is so short it doesn't matter
fn min_n(id_counts: &HashMap<i32, usize>, n: usize) -> Vec<(i32, usize)> {
    let mut counts_vec = id_counts
        .iter()
        .map(|(id, count)| (*id, *count))
        .collect::<Vec<_>>();
    counts_vec.sort_by_key(|(id, count)| *count);
    counts_vec.truncate(n);
    return counts_vec;
}

fn max_n(id_counts: &HashMap<i32, usize>, n: usize) -> Vec<(i32, usize)> {
    let mut counts_vec = id_counts
        .iter()
        .map(|(id, count)| (*id, *count))
        .collect::<Vec<_>>();
    counts_vec.sort_by_key(|(id, count)| *count);
    counts_vec.reverse();
    counts_vec.truncate(n);
    return counts_vec;
}
