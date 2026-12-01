mod day1;

use day1::calculate_product;

fn main() {
    // day1
    let (most, least) = calculate_product().expect("F day1");
    println!("day1: Most: {most}, Least: {least}");
}
