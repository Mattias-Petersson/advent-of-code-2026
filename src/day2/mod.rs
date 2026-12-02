use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn exercise() {
    let input = input_to_instructions().unwrap();
    let mut start = 'r';
    let mut total: u16 = 0;
    for c in input {
        total += traverse(start, c);
        start = c;
    }
    println!("Total distance day 2 is {}", total);


}

fn input_to_instructions() -> Result<Vec<char>, Box<dyn Error>> {
    let file = File::open("src/day2/input.txt")?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(line.chars().collect())
}

fn traverse(start: char, end: char) -> u16 {
    let element_count = 6;

    if start == end {
        return element_count;
    }
    let positions_values: HashMap<char, u16> = HashMap::from([
        ('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)
    ]);

    let start = positions_values.get(&start).unwrap();
    let end = positions_values.get(&end).unwrap();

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
        let mut start = 'r';
        let input_vec = ['v', 'v', 'v', 'v', 'v', 'v'];
        let mut total = 0;
        for c in input_vec {
            total += traverse(start, c);
            start = c;
        }
        assert_eq!(total, 35);
    }
}