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
struct OptionSurroundingCells {
    top: Option<char>,
    left: Option<char>,
    right: Option<char>,
    bottom: Option<char>,
}

impl OptionSurroundingCells {
    fn new() -> Self {
        OptionSurroundingCells {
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
    update_all_cells(&mut grid);

    println!("Day 9 cost: {}", calculate_cost(&grid));
}

fn calculate_cost(input: &Grid) -> usize {
    let mut cost: usize = 0;
    for (i, row) in input.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            let factor = 1 + i + 1000 * j;
            match cell {
                '.' => continue,
                '#' => continue,
                '|' => cost += factor * 2,
                '-' => cost += factor * 3,
                'F' => cost += factor * 5,
                '7' => cost += factor * 7,
                'L' => cost += factor * 11,
                'J' => cost += factor * 13,
                _ => unreachable!(),
            }
        }
    }
    cost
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

fn update_all_cells(input: &mut Grid) {
    loop {
        let mut changed: bool = false;
        for row_idx in 0..input.len() {
            for col_idx in 0..input[row_idx].len() {
                if input[row_idx][col_idx] != '.' {
                    continue;
                }
                if update_curr_pos(
                    &mut *input,
                    &Position {
                        row: row_idx,
                        col: col_idx,
                    },
                ) {
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn update_curr_pos(input: &mut Grid, pos: &Position) -> bool {
    let surr = get_surrounding_cells(input, pos);

    // Not wall or '#'
    let possible = [
        surr.top.is_some(),
        surr.bottom.is_some(),
        surr.left.is_some(),
        surr.right.is_some(),
    ];

    // - or |
    let required = [
        surr.top.is_some_and(|c| c != '.'),
        surr.bottom.is_some_and(|c| c != '.'),
        surr.left.is_some_and(|c| c != '.'),
        surr.right.is_some_and(|c| c != '.'),
    ];

    let count = |a: &[bool; 4]| a.iter().filter(|&&b| b).count();
    let chosen = if count(&possible) == 2 {
        possible
    } else if count(&required) == 2 {
        required
    } else {
        return false;
    };

    let shape = match chosen {
        [true, true, false, false] => '|',
        [false, false, true, true] => '-',
        [false, true, false, true] => 'F',
        [false, true, true, false] => '7',
        [true, false, false, true] => 'L',
        [true, false, true, false] => 'J',
        _ => return false,
    };
    input[pos.row][pos.col] = shape;
    true
}

fn get_cell(input: &Grid, row: usize, col: usize, facing: &[char]) -> Option<char> {
    input
        .get(row)?
        .get(col)
        .copied()
        .filter(|&cell| cell == '.' || facing.contains(&cell))
}

fn get_surrounding_cells(input: &Grid, curr: &Position) -> OptionSurroundingCells {
    let mut surrounding_cells = OptionSurroundingCells::new();

    surrounding_cells.top = curr
        .row
        .checked_sub(1)
        .and_then(|row| get_cell(input, row, curr.col, &['|', 'F', '7']));

    surrounding_cells.bottom = get_cell(input, curr.row + 1, curr.col, &['|', 'L', 'J']);

    surrounding_cells.left = curr
        .col
        .checked_sub(1)
        .and_then(|col| get_cell(input, curr.row, col, &['-', 'F', 'L']));

    surrounding_cells.right = get_cell(input, curr.row, curr.col + 1, &['-', '7', 'J']);

    surrounding_cells
}
