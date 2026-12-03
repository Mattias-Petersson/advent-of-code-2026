use std::{
    collections::HashSet,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Point {
    row: usize,
    col: usize,
}
impl Point {
    fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

pub fn exercise() {
    let input = read_input().unwrap();
    let tree_indices = get_all_tree_tiles(&input);

    println!("Len is {}", count_all_squares(&input, &tree_indices));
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

fn get_all_tree_tiles(input: &[Vec<char>]) -> Vec<Point> {
    // Tree if the element at index[i][j] is a '#'
    let mut res: Vec<Point> = Vec::new();

    for (row, line) in input.iter().enumerate() {
        for (col, &ch) in line.iter().enumerate() {
            if ch == '#' {
                res.push(Point::new(row, col))
            }
        }
    }
    res
}

fn count_all_squares(input: &[Vec<char>], indices: &[Point]) -> usize {
    let mut all_squares: HashSet<[Point; 4]> = HashSet::new();
    for (i, point_a) in indices.iter().enumerate() {
        for point_b in indices.iter().skip(i + 1) {
            for mut square in rotation_calculation(input, point_a, point_b) {
                square.sort();
                all_squares.insert(square);
            }
        }
    }
    all_squares.len()
}

fn rotation_calculation(input: &[Vec<char>], point_a: &Point, point_b: &Point) -> Vec<[Point; 4]> {
    let mut squares = Vec::new();

    let dr = point_b.row as isize - point_a.row as isize;
    let dc = point_b.col as isize - point_a.col as isize;

    let new_point_left_a = (point_a.row as isize - dc, point_a.col as isize + dr);
    let new_point_left_b = (point_b.row as isize - dc, point_b.col as isize + dr);

    if is_tree(input, &new_point_left_a) && is_tree(input, &new_point_left_b) {
        squares.push([
            *point_a,
            *point_b,
            Point::new(new_point_left_a.0 as usize, new_point_left_a.1 as usize),
            Point::new(new_point_left_b.0 as usize, new_point_left_b.1 as usize),
        ]);
    }

    let new_point_right_a = (point_a.row as isize + dc, point_a.col as isize - dr);
    let new_point_right_b = (point_b.row as isize + dc, point_b.col as isize - dr);

    if is_tree(input, &new_point_right_a) && is_tree(input, &new_point_right_b) {
        squares.push([
            *point_a,
            *point_b,
            Point::new(new_point_right_a.0 as usize, new_point_right_a.1 as usize),
            Point::new(new_point_right_b.0 as usize, new_point_right_b.1 as usize),
        ]);
    }

    squares
}

fn is_tree(input: &[Vec<char>], point: &(isize, isize)) -> bool {
    if point.0 < 0 || point.0 >= input.len() as isize {
        return false;
    }
    if point.1 < 0 || point.1 >= input[0].len() as isize {
        return false;
    }

    input[point.0 as usize][point.1 as usize] == '#'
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

        let tree_indices = get_all_tree_tiles(&input);
        assert_eq!(count_all_squares(&input, &tree_indices), 1);
    }
}
