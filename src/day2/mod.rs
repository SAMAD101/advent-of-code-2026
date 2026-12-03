use std::{collections::HashMap, io::Error};

pub fn calc_dist_1() -> Result<u16, Error> {
    let program: Vec<&str> = include_str!("input.txt")
        .trim()
        .split("")
        .filter(|char| char != &"")
        .map(|char| char)
        .collect();

    Ok(calc_dist(&program))
}

pub fn calc_dist_2() -> Result<u16, Error> {
    let program: Vec<&str> = include_str!("input.txt")
        .trim()
        .split("")
        .filter(|char| char != &"")
        .map(|char| char)
        .collect();

    let optimized_program: Vec<&str> = ["r", "v", "b", "g", "y", "o"]
        .iter()
        .flat_map(|c| program.iter().filter(move |p| *p == c))
        .copied()
        .collect();

    Ok(calc_dist(&optimized_program))
}

fn calc_dist(program: &[&str]) -> u16 {
    let pattern: HashMap<&str, u8> =
        HashMap::from([("r", 0), ("o", 1), ("y", 2), ("g", 3), ("b", 4), ("v", 5)]);
    let mut start_pt = "r";
    let mut total_dist: u16 = 0;
    for i in 0..program.len() {
        let dest_pt = program[i];
        let (start_idx, dest_idx) = (
            pattern.get(start_pt).unwrap(),
            pattern.get(dest_pt).unwrap(),
        );
        let diff = dest_idx.checked_signed_diff(*start_idx).unwrap();
        if diff.is_negative() {
            total_dist = total_dist + u16::try_from(6 + diff).expect("Integer conversion error");
        } else if diff == 0 {
            total_dist = total_dist + 6u16;
        } else {
            total_dist = total_dist + u16::try_from(diff).expect("Integer conversion error");
        }
        start_pt = program[i];
    }

    total_dist
}
