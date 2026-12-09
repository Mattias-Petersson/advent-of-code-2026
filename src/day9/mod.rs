use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

type Grid = Vec<Vec<char>>;

struct Position {
    row: usize,
    col: usize,
}

#[derive(Debug)]
struct Temp {
    top: Option<char>,
    left: Option<char>,
    right: Option<char>,
    bottom: Option<char>,
}

impl Temp {
    fn new() -> Self {
        Temp {
            top: None,
            left: None,
            right: None,
            bottom: None,
        }
    }
}

/**
 * # is an obstruction; no traces can pass through this tile.
 * . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
 * | is a vertical trace. It connects to the tiles above and below it.
 * - is a horizontal trace. It connects to its left and right.
 *
 * Corners:
 * F connects to the tile below it and the tile to the right.
 * 7 connects to the tile below it and the tile to the left.
 * L connects to the tile above it and the tile to the right.
 * J connects to the tile above it and the tile to the left.
 */
pub fn exercise() {
    let mut grid = read_input().unwrap();
    println!("Original \n{:?}", grid);
    // fill_corners(&mut grid);
    // fill_obstructions(&mut grid);
    let temp = Position { row: 0, col: 0};
    let positions = get_surrounding_cells(&grid, temp);

    println!("Updated \n{:?}", positions);
}

fn read_input() -> Result<Grid, Box<dyn Error>> {
    let mut res = Vec::new();
    let file = File::open("src/day9/input.txt")?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        let resultant_vec = line.chars().collect();
        res.push(resultant_vec);
    }
    Ok(res)
}

fn update_all_cells(inpu: &mut Grid) {}

fn get_surrounding_cells(input: &Grid, curr: Position) -> Temp {
    let mut surrounding_cells: Temp = Temp::new();
    if curr.row != 0 {
        surrounding_cells.top = Some(input[curr.row - 1][curr.col]);
    }
    if curr.row < input.len() - 1 {
        surrounding_cells.bottom = Some(input[curr.row + 1][curr.col]);
    }
    if curr.col != 0 {
        surrounding_cells.left = Some(input[curr.row][curr.col - 1])
    }
    if curr.col < input[0].len() - 1 {
        surrounding_cells.right = Some(input[curr.row][curr.col + 1]);
    }
    surrounding_cells
}

