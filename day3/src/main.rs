use std::{
    collections::{HashMap, HashSet},
    fs,
};
const FILENAME: &str = "./input/input.txt";

const VERTEX_CHAR: char = '#';

fn main() {
    let input = parse_input(FILENAME);

    let mut total_aligned_squares = 0;
    for vertex_1 in input.vertices.iter() {
        let vertices_in_row = input
            .vertices_by_row
            .get(&vertex_1.0)
            .expect("There should always be vertices in this row");

        for vertex_2 in vertices_in_row {
            if is_aligned_square(&vertex_1, vertex_2, &input.vertices) {
                total_aligned_squares += 1;
            }
        }
    }
    println!("Total ALIGNED squares: {}", total_aligned_squares);

    let mut total_squares = 0;
    for vertex_1 in input.vertices.iter() {
        for vertex_2 in input.vertices.iter() {
            if is_square(vertex_1, vertex_2, &input.vertices) {
                total_squares += 1;
            }
        }
    }
    println!("Total squares: {}", total_squares);
}

fn is_aligned_square(
    vertex_1: &(i32, i32),
    vertex_2: &(i32, i32),
    vertices: &HashSet<(i32, i32)>,
) -> bool {
    if vertex_1 == vertex_2 {
        return false;
    }
    let side_displacement = vertex_2.1 - vertex_1.1;
    if side_displacement < 0 {
        return false;
    }
    // let side_len

    let vertex_3_candidate = (vertex_1.0 + side_displacement, vertex_1.1);
    if !vertices.contains(&vertex_3_candidate) {
        return false;
    }

    let vertex_4_candidate = (vertex_2.0 + side_displacement, vertex_2.1);
    if !vertices.contains(&vertex_4_candidate) {
        return false;
    }

    return true;
}

fn is_square(vertex_1: &(i32, i32), vertex_2: &(i32, i32), vertices: &HashSet<(i32, i32)>) -> bool {
    if vertex_1 == vertex_2 {
        return false;
    }

    let side_displacement = (vertex_2.0 - vertex_1.0, vertex_2.1 - vertex_1.1);
    if side_displacement.0 < 0 || side_displacement.1 <= 0 {
        return false;
    }
    // println!("vertex 1: {:?}", vertex_1);
    // println!("vertex 2: {:?}", vertex_2);
    // println!("side: {:?}", side_displacement);

    let vertex_3_candidate = (
        vertex_1.0 - side_displacement.1,
        vertex_1.1 + side_displacement.0,
    );
    if !vertices.contains(&vertex_3_candidate) {
        return false;
    }

    let vertex_4_candidate = (
        vertex_2.0 - side_displacement.1,
        vertex_2.1 + side_displacement.0,
    );
    if !vertices.contains(&vertex_4_candidate) {
        return false;
    }

    return true;
}

struct ParsedInput {
    vertices: HashSet<(i32, i32)>,
    vertices_by_row: HashMap<i32, Vec<(i32, i32)>>,
}

fn parse_input(filename: &str) -> ParsedInput {
    let vertices = fs::read_to_string(filename)
        .unwrap()
        .lines()
        .enumerate()
        .map(|(row_idx, row)| {
            row.chars()
                .enumerate()
                .filter(|(_, char)| *char == VERTEX_CHAR)
                .map(move |(char_idx, _)| (row_idx as i32, char_idx as i32))
        })
        .flatten()
        .collect::<HashSet<_>>();

    let mut vertices_by_row = HashMap::new();
    vertices.iter().for_each(|vertex| {
        vertices_by_row
            .entry(vertex.0)
            .and_modify(|vertex_list: &mut Vec<(i32, i32)>| vertex_list.push(*vertex))
            .or_insert(vec![*vertex]);
    });
    return ParsedInput {
        vertices: vertices,
        vertices_by_row,
    };
}
