use std::io::Error;

pub fn calculate_product() -> Result<(u32, u32), Error> {
    let mut id_list: Vec<u16> = include_str!("input.txt")
        .lines()
        .map(|n| n.parse().expect("Failed to parse id"))
        .collect();
    id_list.sort_unstable(); // sort in ascending order

    let mut id_counts: Vec<(u16, u8)> = id_list
        .chunk_by(|a, b| a == b)
        .map(|group| (group[0], u8::try_from(group.len()).expect("count over 255")))
        .collect();
    id_counts.sort_by(|a, b| b.1.cmp(&a.1)); // sort by occurrences in descending order
    println!("{id_counts:?}");

    // products of most and least common IDs, taken out of top 3 and bottom 3
    let most = id_counts[..3]
        .iter()
        .map(|&(id, _)| u32::from(id))
        .product();
    let least = id_counts[id_counts.len() - 3..]
        .iter()
        .map(|&(id, _)| u32::from(id))
        .product();

    Ok((most, least))
}
