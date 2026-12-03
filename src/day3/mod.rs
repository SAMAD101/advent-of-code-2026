use std::io::Error;

pub fn cnt_sqrs() -> Result<u16, Error> {
    // Map all input into a 2D vector with booleans. true = tree, false = ground
    let map: Vec<Vec<bool>> = include_str!("input.txt")
        .lines()
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect();

    let (rows, cols) = (map.len(), map[0].len());

    // Count the squares formed by the trees on the map
    let cnt = (0..rows)
        .flat_map(|r| (0..cols).map(move |c| (r, c))) // cells
        .filter(|&(r, c)| map[r][c]) // top-left is a tree
        .flat_map(|(r, c)| (1..(rows - r).min(cols - c)).map(move |d| (r, c, d))) // every size
        .filter(|&(r, c, d)| map[r][c + d] && map[r + d][c] && map[r + d][c + d]) // checking corners
        .count() as u16;

    Ok(cnt)
}

pub fn cnt_sqrs_rotated() -> Result<u16, Error> {
    let map: Vec<Vec<bool>> = include_str!("input.txt")
        .lines()
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect();

    // i16 (signed) so corners above / left of the grid become negative instead of wrapping
    let (rows, cols): (i16, i16) = (map.len() as i16, map[0].len() as i16);
    let n: i16 = rows.max(cols);

    // true if (r, c) is inside the grid and has a tree
    let tree = |r: i16, c: i16| -> bool {
        r >= 0 && c >= 0 && r < rows && c < cols && map[r as usize][c as usize]
    };

    // A side goes b rows down and a cols right, with a >= 1 and b >= 0.
    // Every square has exactly one such side, so each is counted once.
    // b = 0 covers the normal squares from part 1 `[cnt_sqrs]`.
    // Sides: A = (r, c), B = (r + b, c + a), C = (r + b + a, c + a - b) and D = (r + a, c - b)
    let cnt: u16 = (0..rows)
        .flat_map(|r: i16| (0..cols).map(move |c: i16| (r, c))) // cells
        .filter(|&(r, c): &(i16, i16)| tree(r, c)) // first corner is a tree
        .flat_map(|(r, c): (i16, i16)| {
            (1..n).flat_map(move |a: i16| (0..n).map(move |b: i16| (r, c, a, b)))
        }) // every side vector
        .filter(|&(r, c, a, b): &(i16, i16, i16, i16)| {
            tree(r + b, c + a) && tree(r + b + a, c + a - b) && tree(r + a, c - b)
        }) // other 3 corners
        .count() as u16;

    Ok(cnt)
}
