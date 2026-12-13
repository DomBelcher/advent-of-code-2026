use std::fs;

mod mainboard;
mod trace;
use mainboard::Mainboard;

const FILENAME: &str = "./input/test.txt";

fn main() {
    let mainboard = parse_input(FILENAME);
    let mut mainboard = mainboard.expect("parsing error");

    print!("{:?}", mainboard);
    mainboard.repair_corners();

    print!("{:?}", mainboard);

    mainboard.basic_repair();
    print!("{:?}", mainboard);

    // let mut n_repairs = 1;
    // while n_repairs > 0 {
    // println!("repairing...");
    // let n_repairs = mainboard.basic_repair();
    // print!("{:?}", mainboard);
    // }

    let print_cost = mainboard.get_print_cost();
    println!("Print cost: {}", print_cost);

    // println!("Advanced repairing...");
    // while mainboard.damaged_count > 0 {
    //     mainboard.repair(0);
    //     print!("{:?}", mainboard);
    // }
}

fn parse_input(filename: &str) -> Result<Mainboard, ()> {
    return Mainboard::try_from(
        fs::read_to_string(filename)
            .unwrap()
            .lines()
            .collect::<Vec<&str>>(),
    );
}
