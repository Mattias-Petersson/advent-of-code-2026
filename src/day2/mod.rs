use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn exercise() {
    let mut input = input_to_instructions().unwrap();
    maximize_input_distance(&mut input);
    let distance = calculate_distance(&input);
    println!("Total distance day 2 is {}", distance);


}

fn input_to_instructions() -> Result<Vec<char>, Box<dyn Error>> {
    let file = File::open("src/day2/input.txt")?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(line.chars().collect())
}

fn maximize_input_distance(input: &mut [char]) {
    input.sort_by_key(|c| std::cmp::Reverse(position(*c)));
}

fn calculate_distance(input: &[char]) -> u16{
    let mut total = 0;
    let mut start = 'r';
    for c in input {
        total += traverse(start, *c);
        start = *c;
    }
    total
}

fn position(c: char) -> u16 {
    match c {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => unimplemented!(),
    }
}

fn traverse(start: char, end: char) -> u16 {
    let element_count = 6;

    if start == end {
        return element_count;
    }

    let start = position(start);
    let end = position(end);

    (end + element_count - start) % element_count
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_traverse() {
        assert_eq!(traverse('v', 'v'), 6);
        assert_eq!(traverse('r', 'o'), 1);
        assert_eq!(traverse('v', 'r'), 1);
    }

    #[test]
    fn test_program() {
        
        let input_vec = ['v', 'v', 'v', 'v', 'v', 'v'];
        let total = calculate_distance(&input_vec);
        assert_eq!(total, 35);
    }

    #[test]
    fn test_maximize_distance() {
        let mut input_vec: Vec<char> = vec!['v', 'r', 'v', 'b', 'v', 'g'];
        maximize_input_distance(&mut input_vec);
        let total = calculate_distance(&input_vec);
        assert_eq!(total, 33);
    }

    #[test]
    fn test_complete_program() {
        let mut input_vec: Vec<char> = vec!['g', 'r', 'o', 'o', 'v', 'y', 'y', 'o', 'y', 'o'];
        maximize_input_distance(&mut input_vec);
        let total = calculate_distance(&input_vec);
        assert_eq!(total, 55);
    }
}