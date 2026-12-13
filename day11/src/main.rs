use std::fs;

use crate::{instruction::Instruction, int_range_set::IntRangeSet, range::Range};

mod conditional;
mod instruction;
mod int_range_set;
mod range;
mod range_bound;

const FILENAME: &str = "./input/input.txt";

const INITIAL_VALUE: i64 = 2026;

fn main() {
    let instructions = parse_input(FILENAME).expect("Parsing error");
    println!("there are {} instructions", instructions.len());

    let mut acc = INITIAL_VALUE;
    for instruction in instructions.iter() {
        acc = instruction.apply_to(acc);
    }
    println!("Output: {}", acc);

    let mut unwound_accs = IntRangeSet::new();
    unwound_accs.insert(Range::of(INITIAL_VALUE));
    // unwound_accs.insert(INITIAL_VALUE);
    for (idx, instruction) in instructions.iter().rev().enumerate() {
        let mut next_unwound = IntRangeSet::new();
        println!("----START OF STEP----");
        println!(
            "Step {} of {} - {} values",
            idx,
            instructions.len(),
            unwound_accs.len()
        );
        // println!("Starting ranges: {:?}", unwound_accs);
        // unwound_accs.print_ranges();
        for range in unwound_accs.ranges() {
            next_unwound.merge(instruction.unwind_range(range));
        }
        println!("----END OF STEP----");
        // println!("End ranges: {:?}", next_unwound);
        unwound_accs = next_unwound;
    }

    println!(
        "There are {} values unwinding to {}:",
        unwound_accs.size(),
        INITIAL_VALUE
    );
    // println!("Unwoud{:?}", unwound_accs.ranges().collect::<Vec<_>>());
    println!("Total values: {}", unwound_accs.size());
}

fn parse_input(filename: &str) -> Result<Vec<Instruction>, ()> {
    return fs::read_to_string(filename)
        .map_err(|_| ())?
        .lines()
        .map(|line| Instruction::try_from(line))
        .collect::<Result<Vec<Instruction>, ()>>();
}
