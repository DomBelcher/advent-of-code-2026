mod parameters;

use std::fs;

use parameters::Parameters;

const FILENAME: &str = "./input/input.txt";

const PASSWORD_OFFSET: usize = 100_000_000_000_000;
// const PASSWORD_OFFSET: usize = 0;

fn main() {
    let params = parse_input(FILENAME);
    if params.is_err() {
        panic!("Oh no");
    }
    let params = params.expect("oh no");
    let extended = extend_password(&params.seed, 0, params.length + params.start);
    let password = &extended[(params.start - 1)..(params.start + params.length - 1)];
    println!("Password: {}", password);

    let mut required_steps = calculate_required_steps(
        params.seed.len(),
        PASSWORD_OFFSET + params.start + params.length,
    );
    println!("Required steps: {}", required_steps);

    let start = PASSWORD_OFFSET + params.start - 1;
    let end = PASSWORD_OFFSET + params.start + params.length - 1;

    let mut indices = (start..end).collect::<Vec<usize>>();
    let mut password_len = params.seed.len() + required_steps * (required_steps + 1) / 2;
    // the required steps calculation is sometimes off by one, idk why
    // this corrects for that
    if password_len < PASSWORD_OFFSET + params.start + params.length {
        required_steps += 1;
        password_len = params.seed.len() + required_steps * (required_steps + 1) / 2;
    }
    println!("Password len: {}", password_len);

    let mut step_idx = required_steps;
    while step_idx > 0 {
        indices = fold_password(params.seed.len(), &indices, step_idx, password_len);
        password_len -= step_idx;
        step_idx -= 1;
    }
    println!("Password len: {}", password_len);
    println!("{:?}", indices);
    let seed_chars = params.seed.chars().collect::<Vec<char>>();
    let password = indices
        .iter()
        .map(|idx| seed_chars[*idx])
        .collect::<String>();
    println!("Password: {:?}", password);
}

fn fold_password(
    target_length: usize,
    password_indices: &Vec<usize>,
    step_idx: usize,
    password_len: usize,
) -> Vec<usize> {
    let extension_start = step_idx;
    let extension_end = 2 * step_idx;

    // 60
    let folded_password_len = password_len - step_idx;

    // new_indices.iter_mut().f
    return password_indices
        .iter()
        .map(|idx| {
            if idx < &folded_password_len {
                return *idx;
            }
            return extension_start - 1 + (password_len - *idx - 1);
            // return *idx;
        })
        .collect();

    // return new_indices;
}

fn extend_password(password: &String, step_idx: usize, target_length: usize) -> String {
    if password.len() >= target_length {
        return password.clone();
    }

    let extension = password[step_idx..(2 * step_idx + 1)]
        .chars()
        .rev()
        .collect::<String>();

    let mut new_password = password.clone();
    new_password.push_str(extension.as_str());

    return extend_password(&new_password, step_idx + 1, target_length);
}

fn parse_input(filename: &str) -> Result<Parameters, ()> {
    return Parameters::try_from(
        fs::read_to_string(filename)
            .unwrap()
            .lines()
            .collect::<Vec<&str>>(),
    );
}

fn calculate_required_steps(seed_len: usize, required_len: usize) -> usize {
    return (ceil_sqrt(1 + 4 * (2 * required_len - 2 * seed_len)) - 1) / 2;
}

fn ceil_sqrt(v: usize) -> usize {
    let isqrt = v.isqrt();
    if isqrt.pow(2) == v {
        return isqrt;
    }
    return isqrt + 1;
}

// seed_len + 1/2 * n * (n + 1) >= (start + len)
// 2 * seed_len + n^2 + n >= 2 * req_len
// n^2 + n + (2 * seed_len - 2 * req_len) >= 0
// a = 1, b = 1, c = 2 * seed_len - 2 * req_len
// n = (-1 + sqrt(1 + 4 * (2 * req_len - 2 * seed_len))) / 2

// n^2 + n + (1 + 2 * seed_len - 2 * start - 2 * len) = 0
// n = (-1 + sqrt(1 - 4 * (1 + 2 * seed_len - 2 * start - 2 * len))) / 2

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(calculate_required_steps(0, 1), 1);

        assert_eq!(calculate_required_steps(5, 68), 11);
    }
}
