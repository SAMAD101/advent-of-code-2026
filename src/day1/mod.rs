use std::io::Error;

pub fn calculate_product() -> Result<(u32, u32), Error> {
    let mut id_list: Vec<u32> = include_str!("input.txt")
        .lines()
        .map(|n| n.parse())
        .collect::<Result<_, _>>()
        .expect("Failed to read file");
    id_list.sort_unstable();

    let mut id_counts: Vec<(u32, usize)> = id_list
        .chunk_by(|a, b| a == b)
        .map(|group| (group[0], group.len()))
        .collect();
    id_counts.sort_by(|a, b| b.1.cmp(&a.1));

    // product of most and least common IDs
    let most = id_counts[..3].iter().map(|(id, _)| id).product();
    let least = id_counts[id_counts.len() - 3..]
        .iter()
        .map(|(id, _)| id)
        .product();

    Ok((most, least))
}
