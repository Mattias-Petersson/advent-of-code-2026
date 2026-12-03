use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn exercise() {
    let input = read_input().unwrap();
    println!("{}", count_squares(&input));
}

fn read_input() -> Result<Vec<Vec<char>>, Box<dyn Error>> {
    let mut res: Vec<Vec<char>> = Vec::new();
    let file = File::open("src/day3/input.txt")?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        res.push(line?.chars().collect());
    }
    Ok(res)
}

fn count_squares(input: &[Vec<char>]) -> u32 {
    let mut total = 0;

    for (row, line) in input.iter().enumerate() {
        let mut col_indices: Vec<usize> = Vec::new();

        for (col, &ch) in line.iter().enumerate() {
            if ch == '#' {
                col_indices.push(col);
            }
        }
        total += look_over_row(input, row, &col_indices)
    }
    total
}

fn look_over_row(input: &[Vec<char>], row: usize, cols: &[usize]) -> u32 {
    if cols.len() == 1 {
        return 0;
    }
    let mut total: u32 = 0;
    for (i, &col1) in cols.iter().enumerate() {
        for &col2 in cols.iter().skip(i + 1) {
            let dist = col2 - col1;

            if row + dist >= input.len() {
                continue;
            }
            if input[row + dist][col1] == '#' && input[row + dist][col2] == '#' {
                total += 1;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one_square() {
        let input: Vec<Vec<char>> = vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
        ];
        assert_eq!(count_squares(&input), 1);
    }
}
