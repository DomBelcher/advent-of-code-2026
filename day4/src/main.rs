use std::{fs, time::Instant};

const FILENAME: &str = "./input/input.txt";

#[derive(Clone, Copy, PartialEq, Eq)]
enum BarcodeColour {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}

impl TryFrom<char> for BarcodeColour {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        return match value {
            'r' => Ok(BarcodeColour::RED),
            'o' => Ok(BarcodeColour::ORANGE),
            'y' => Ok(BarcodeColour::YELLOW),
            'g' => Ok(BarcodeColour::GREEN),
            'b' => Ok(BarcodeColour::BLUE),
            'v' => Ok(BarcodeColour::VIOLET),
            _ => Err(()),
        };
    }
}

fn main() {
    let barcodes = parse_input(FILENAME);
    let p1_start_instant = Instant::now();

    let mut total_instructions = 0;
    for barcode in barcodes.iter() {
        let parsed_barcode = parse_barcode(&barcode);
        let n_instructions = solve_barcode(&parsed_barcode);
        total_instructions += n_instructions;
    }
    println!("Total instructions: {}", total_instructions);
    println!(
        "Part 1 solved in {}μs",
        p1_start_instant.elapsed().as_micros()
    );

    let p2_start_instant = Instant::now();

    let full_barcode = barcodes
        .iter()
        .map(|barcode| parse_barcode(barcode))
        .flatten()
        .collect::<Vec<Option<BarcodeColour>>>();

    let n_instructions = solve_barcode(&full_barcode);
    println!("Can print full barcode in {} instructions", n_instructions);
    println!(
        "Part 2 solved in {}μs",
        p2_start_instant.elapsed().as_micros()
    );
    println!("Total time: {}μs", p1_start_instant.elapsed().as_micros());
}

fn solve_barcode(barcode: &Vec<Option<BarcodeColour>>) -> usize {
    // I don't know if this is any faster than simply running try_solve all the time and ignoring the trivial cases
    // it doesn't really matter ¯\_(ツ)_/¯
    // update: it barely seems to make a difference either way
    let barcode_len = barcode.len();
    let n_ineligible = barcode.iter().filter(|stripe| stripe.is_none()).count();
    if n_ineligible == 0 {
        return min_instructions(
            &barcode
                .iter()
                .map(|stripe| stripe.expect("No Nones in vec"))
                .collect::<Vec<BarcodeColour>>(),
        );
    }

    // trivial case, use any colour for the barcode
    if n_ineligible == barcode_len {
        return 1;
    }

    // trivial case, only one colour set, use that for the barcode
    if n_ineligible == barcode_len - 1 {
        return 1;
    }

    for n_instructions in 1..barcode.len() {
        if try_solve(barcode, n_instructions) {
            return n_instructions;
        }
    }
    return barcode.len();
}

fn try_solve(barcode: &Vec<Option<BarcodeColour>>, n_instructions: usize) -> bool {
    let mut pattern = barcode[..n_instructions].to_vec();

    for position_idx in 0..barcode.len() {
        let pattern_idx = position_idx % n_instructions;
        let barcode_stripe_colour = barcode[position_idx];
        let pattern_stripe_colour = pattern[pattern_idx];

        // if barcode stripe colour is known, it must match the pattern colour
        if barcode_stripe_colour.is_some() && pattern_stripe_colour.is_some() {
            if barcode_stripe_colour.expect("is_some required here")
                != pattern_stripe_colour.expect("is_some required here")
            {
                return false;
            }
        }

        // if the barcode stripe colour is known, and no pattern colour is determined, the pattern colour must be the stripe colour
        if barcode_stripe_colour.is_some() && pattern_stripe_colour.is_none() {
            pattern[pattern_idx] = Some(barcode_stripe_colour.expect("is_some required here"));
        }

        // if the barcode stripe colour is unknown, it doesn't matter if the pattern colour is known
    }

    return true;
}

fn min_instructions(barcode: &Vec<BarcodeColour>) -> usize {
    for n_instructions in 1..barcode.len() {
        if prints_correct_barcode(barcode, n_instructions) {
            return n_instructions;
        }
    }
    return barcode.len();
}

fn prints_correct_barcode(barcode: &Vec<BarcodeColour>, n_instructions: usize) -> bool {
    let pattern = barcode[..n_instructions].to_vec();
    for position_idx in 0..barcode.len() {
        let pattern_idx = position_idx % n_instructions;
        if barcode[position_idx] != pattern[pattern_idx] {
            return false;
        }
    }
    return true;
}

fn parse_input(filename: &str) -> Vec<Vec<char>> {
    return fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.chars().collect())
        .collect();
}

fn parse_barcode(barcode: &Vec<char>) -> Vec<Option<BarcodeColour>> {
    return barcode
        .iter()
        .map(|c| BarcodeColour::try_from(*c).ok())
        .collect::<Vec<Option<BarcodeColour>>>();
}
