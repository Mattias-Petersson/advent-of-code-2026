pub fn exercise() {
    let seed = "qkftmdcw";
    let start_pos = 1485 + 100000000000000;
    let length = 16;

    let password = generate_password(seed, start_pos, length);
    println!("{}", password);
}

fn pq(pos: usize, len_seed: usize) -> usize {
    // Pq formula multiplied by four to get integers
    (8 * (pos - len_seed) + 1).isqrt().div_ceil(2)
}

fn part_two(seed: &[u8], pos: usize) -> u8 {
    let seed_len = seed.len();
    if pos < seed_len {
        return seed[pos];
    }
    // Triangular sum, x * (x -1) / 2 for block idx, solve using PQ and get block_idx = x
    let block_idx = pq(pos, seed_len);
    // Starts is the length of the seed (not counted) +
    let starts = seed_len + block_idx * (block_idx - 1) / 2;
    let offset = pos - starts;
    part_two(seed, 2 * (block_idx - 1) - offset)
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let real_start = start - 1;
    let seed_bytes = seed.as_bytes();
    (real_start..real_start + length)
        .map(|pos| part_two(seed_bytes, pos) as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let seed = "abcde";

        let start_pos = 60;
        let length = 8;

        let password = generate_password(seed, start_pos, length);
        assert_eq!(password, "dceacbed");
    }
}
