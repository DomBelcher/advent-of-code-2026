use std::fs;

mod coords;
mod direction;
mod mainboard;
mod mainboard_graph;
mod tile;
mod trace;
use mainboard::Mainboard;

use crate::mainboard_graph::MainboardGraph;

const FILENAME: &str = "./input/input.txt";

fn main() {
    let mainboard = parse_input(FILENAME);
    let mut mainboard = MainboardGraph::from(&mainboard.expect("parsing error"));

    print!("{:?}", mainboard);
    loop {
        let n_repairs = mainboard.simple_repair();
        if n_repairs == 0 {
            break;
        }
    }

    print!("{:?}", mainboard);

    // mainboard.basic_repair();
    // print!("{:?}", mainboard);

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
