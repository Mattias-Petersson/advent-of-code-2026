use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn exercise() {
    let input = read_input().unwrap();

    let part_one_sum: u32 = input
        .iter()
        .map(|instruction| count_instructions(instruction))
        .sum();
    println!("Day 3 part 1 is {}", part_one_sum);

    let concatenated_barcode = input.concat();
    let part_two_sum = count_instructions(&concatenated_barcode);

    println!("Day 3 part 2 is {}", part_two_sum)
}

fn read_input() -> Result<Vec<String>, Box<dyn Error>> {
    let mut res: Vec<String> = Vec::new();
    let file = File::open("src/day4/input.txt")?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        res.push(line?.to_string());
    }
    Ok(res)
}

fn count_instructions(input: &str) -> u32 {
    let len = input.len();
    for i in 1..=len {
        if check_periodicity(input.as_bytes(), i) {
            return i as u32;
        }
    }
    unreachable!()
}

fn check_periodicity(input: &[u8], len: usize) -> bool {
    let mut groups = vec![None; len];

    for (i, &character) in input.iter().enumerate() {
        if character == b'?' {
            continue;
        }

        let group = &mut groups[i % len];

        if let Some(existing) = group {
            if *existing != character {
                return false;
            }
        } else {
            *group = Some(character)
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_barcode() {
        let empty_input = "???";
        let instr = count_instructions(empty_input);
        assert_eq!(instr, 1);
    }

    #[test]
    fn test_one_instruction_barcode() {
        let almost_empty = "??b?????";
        assert_eq!(count_instructions(almost_empty), 1);
    }

    #[test]
    fn test_general_barcode() {
        let barcode = "o??v???y";
        assert_eq!(count_instructions(barcode), 5);
    }

    #[test]
    fn test_general_barcode2() {
        let barcode = "??bg?v??";
        assert_eq!(count_instructions(barcode), 4);
    }

    #[test]
    fn test_non_wildcard_barcode() {
        let barcode = "abcdef";
        assert_eq!(count_instructions(barcode), 6);
    }
}
