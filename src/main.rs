mod day1;
mod day2;

use day1::calc_prod;
use day2::{calc_dist_1, calc_dist_2};

fn main() {
    // day1 - Dusty Shed
    let (most, least) = calc_prod().expect("F day1");
    println!("day1: Most = {most}, Least = {least}");

    // day 2 - Fulminated Farmland
    let (output1, output2) = (
        calc_dist_1().expect("F day 2p1"),
        calc_dist_2().expect("F day 2p2"),
    );
    println!("day2: Distance1 = {output1}, Distance2 = {output2}");
}
