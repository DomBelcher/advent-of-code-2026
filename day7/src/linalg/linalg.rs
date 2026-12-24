use std::cmp::min;

use crate::linalg::matrix::{self, print_matrix};

pub fn solve(matrix: &Vec<Vec<i32>>, values: &Vec<i32>) -> Vec<i32> {
    let n_rows = matrix.len();
    let n_cols = matrix[0].len();
    let n_vars = n_cols;

    let mut var_max_vals = find_max_var_values(matrix, values);
    let mut augmented_matrix = matrix.clone();

    for row_idx in 0..n_rows {
        augmented_matrix[row_idx].push(values[row_idx]);
    }

    matrix::reduce_matrix(&mut augmented_matrix);
    println!(
        "augmented matrix dim: ({},{})",
        augmented_matrix.len(),
        augmented_matrix[0].len()
    );
    let (aug_m, aug_vals) = split_augmented_matrix(&augmented_matrix);
    var_max_vals = combine_max_vals(&var_max_vals, &find_max_var_values(&aug_m, &aug_vals));

    // println!("Max vals: {:?}", var_max_vals);

    // reorder_rows(&mut augmented_matrix);
    // print_matrix(&augmented_matrix);
    // return;
    let n_zero_cols = count_zero_cols(&augmented_matrix);
    let n_zero_rows = count_zero_rows(&augmented_matrix);
    let rank = n_rows - n_zero_rows;
    let n_slack_vars = n_cols - rank;

    println!("n zero cols: {}", n_zero_cols);
    println!("n zero rows: {}", n_zero_rows);
    println!("matrix rank: {}", rank);
    println!("n slack vars: {}", n_slack_vars);

    let slack_var_indices = find_slack_var_indices(&augmented_matrix, n_slack_vars);
    let n_slack_vars = slack_var_indices.len();

    println!("slack var indices: {:?}", slack_var_indices);

    let mut solution_matrix = augmented_matrix.clone();

    for row_idx in 0..n_rows {
        for slack_idx in 0..n_slack_vars {
            solution_matrix[row_idx].push(0);
        }
    }
    println!(
        "solution matrix dim: ({},{}), {} slack vars",
        solution_matrix[0].len(),
        solution_matrix.len(),
        n_slack_vars
    );

    for slack_idx in 0..n_slack_vars {
        let mut slack_row = vec![0; n_cols + n_slack_vars + 1];
        slack_row[slack_var_indices[slack_idx]] = 1;

        slack_row[n_cols + slack_idx + 1] = 1;
        solution_matrix.push(slack_row);
    }

    matrix::reduce_matrix(&mut solution_matrix);

    println!("Reordering rows:");
    // print_matrix(&solution_matrix);
    reorder_rows(&mut solution_matrix);
    println!("-----");
    println!(
        "Matrix shape: ({},{})",
        solution_matrix.len(),
        solution_matrix[0].len()
    );
    // print_matrix(&solution_matrix);

    let solution = solve_reduced_matrix(&solution_matrix, n_slack_vars, n_vars, &slack_var_indices);
    // println!("solution: {:?}", solution);
    return solution;
}

fn find_slack_var_indices(matrix: &Vec<Vec<i32>>, n_slack_vars: usize) -> Vec<usize> {
    let n_cols = matrix[0].len();

    let mut indices = vec![];

    // for i in 0..n_slack_vars {
    for col_idx in 0..n_cols {
        // if indices.contains(&col_idx) {
        //     continue;
        // }

        if matrix
            .iter()
            .map(|row| row[col_idx])
            .filter(|v| *v != 0)
            .count()
            > 1
        {
            indices.push(col_idx)
        }
        if indices.len() == n_slack_vars {
            break;
        }
    }
    // }

    // if indices.len() != n_slack_vars {
    //     println!(
    //         "found {} slack vars, needed {}",
    //         indices.len(),
    //         n_slack_vars
    //     );
    //     panic!()
    // }

    return indices;
}

fn count_zero_rows(matrix: &Vec<Vec<i32>>) -> usize {
    return matrix
        .iter()
        .filter(|row| row.iter().all(|v| *v == 0))
        .map(|_| 1_usize)
        .sum::<usize>();
}

fn count_zero_cols(matrix: &Vec<Vec<i32>>) -> usize {
    let n_cols = matrix[0].len();

    return (0..n_cols)
        .into_iter()
        .filter(|col_idx| {
            return matrix.iter().map(|row| row[*col_idx]).all(|v| v == 0);
        })
        .count();
}

fn solve_reduced_matrix(
    matrix: &Vec<Vec<i32>>,
    n_slack_vars: usize,
    n_vars: usize,
    slack_var_indices: &Vec<usize>,
) -> Vec<i32> {
    let mut solution = vec![0; n_vars];
    let n_rows = matrix.len();
    let n_cols = matrix[0].len();

    // println!("reduced matrix:");
    // print_matrix(matrix);
    // println!("n_cols: {}, n_slack_vars: {}, iter: {:?}", n_cols, n_slack_vars, (n_cols-n_slack_vars-1..n_cols).collect::<Vec<usize>>());

    for var_idx in 0..n_vars {
        // if slack_var_indices.contains(&row_idx) {
        //     // slack variable - skip
        //     continue;
        // }
        // println!("solving with {:?}", matrix[var_idx][n_cols-n_slack_vars-1..].to_vec());
        solution[var_idx] = matrix[var_idx][n_cols - n_slack_vars - 1..].iter().sum();
    }

    return solution;
}

fn reorder_rows(matrix: &mut Vec<Vec<i32>>) {
    let n_rows = matrix.len();
    let n_cols = matrix[0].len();
    let square_dim = min(n_cols, n_rows);

    for row_idx in 0..square_dim {
        if matrix[row_idx][row_idx] == -1 {
            matrix::scale_matrix_row_by(matrix, row_idx, -1);
            continue;
        } else if matrix[row_idx][row_idx] == 1 {
            continue;
        }

        let mut swap_row_idx = None;
        for i in (row_idx + 1)..n_rows {
            // if row_idx == i {
            //     continue;
            // }

            if matrix[i][row_idx] == -1 {
                matrix::scale_matrix_row_by(matrix, i, -1);
                swap_row_idx = Some(i);
                break;
            } else if matrix[i][row_idx] == 1 {
                swap_row_idx = Some(i);
                break;
            }
        }

        if swap_row_idx.is_some() {
            let tmp_row_a = matrix[row_idx].clone();
            let tmp_row_b = matrix[swap_row_idx.unwrap()].clone();

            matrix[swap_row_idx.unwrap()] = tmp_row_a;
            matrix[row_idx] = tmp_row_b;
        }
    }
}

fn find_max_var_values(matrix: &Vec<Vec<i32>>, values: &Vec<i32>) -> Vec<i32> {
    let n_rows = matrix.len();
    let n_cols = matrix[0].len();
    let mut var_max_values = vec![i32::MAX; n_cols];

    for row_idx in 0..n_rows {
        let row_y = values[row_idx];
        if matrix[row_idx].iter().any(|v| *v < 0) {
            continue;
        }

        for col_idx in 0..n_cols {
            let val = matrix[row_idx][col_idx];
            if val == 0 {
                continue;
            }

            if row_y % val == 0 {
                var_max_values[col_idx] = min(row_y / val, var_max_values[col_idx])
            } else {
                var_max_values[col_idx] = min(row_y / val + 1, var_max_values[col_idx])
            }
        }
    }

    return var_max_values;
}

fn combine_max_vals(max_vals_1: &Vec<i32>, max_vals_2: &Vec<i32>) -> Vec<i32> {
    let n_vars = max_vals_1.len();
    return (0..n_vars)
        .map(|idx| min(max_vals_1[idx], max_vals_2[idx]))
        .collect::<Vec<i32>>();
}

fn split_augmented_matrix(matrix: &Vec<Vec<i32>>) -> (Vec<Vec<i32>>, Vec<i32>) {
    let n_rows = matrix.len();
    let n_cols = matrix[0].len();

    return (
        matrix
            .iter()
            .map(|row| row[..(n_cols - 1)].to_vec())
            .collect::<Vec<Vec<i32>>>(),
        matrix
            .iter()
            .map(|row| row.last().unwrap().clone())
            .collect::<Vec<i32>>(),
    );
}
