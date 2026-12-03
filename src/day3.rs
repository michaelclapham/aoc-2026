use std::collections::{BTreeSet};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Square {
    top: usize,
    left: usize,
    size: usize, // 2 would be a 2x2 square
    is_rotated: bool,
}

fn find_squares(grid: &Vec<Vec<bool>>) -> Vec<Square> {
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);

    let mut squares = Vec::new();

    for top in 0..rows {
        for left in 0..cols {
            // If no tree at current top left position, move on
            if !grid[top][left] {
                continue;
            }

            // Max size to consider
            let max_size = (rows - top).min(cols - left);

            // If other 3 corners for given size have tree
            // then add tree
            for size in 1..=max_size {
                let bottom = top + size - 1;
                let right = left + size - 1;

                if grid[top][right]
                    && grid[bottom][left]
                    && grid[bottom][right]
                {
                    squares.push(Square { top, left, size, is_rotated: false });
                }
            }
        }
    }
    squares
}

fn num_squares_including_diamonds(grid: &Vec<Vec<bool>>) -> i64 {
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);


    let mut unique_squares: BTreeSet<Square> = BTreeSet::new();

    for top in 0..rows {
        for left in 0..cols {
            // If no tree at current top left position, move on
            if !grid[top][left] {
                continue;
            }

            // - Check for regular non rotated squares
            // Max size to consider
            let max_size = (rows - top).min(cols - left);

            // If other 3 corners for given size have tree
            // then add tree
            for size in 1..=max_size {
                let bottom = top + size - 1;
                let right = left + size - 1;

                if grid[top][right]
                    && grid[bottom][left]
                    && grid[bottom][right]
                {
                    unique_squares.insert(Square { top, left, size, is_rotated: false });
                }
            }

            // - Check for rotated squares (diamonds)
            // Diamonds have a larger max size
            let max_size = ((rows - 1 - top) / 2).min((cols - 1 - left) / 2);

            for size in 1..=max_size {
                let center_row = top + size;
                let center_col = left + size;
                let bottom = top + 2 * size;
                let right = left + 2 * size;

                // We already checked for a tree in top left (North)
                // position previously.
                // Now check other 3 cardinal points of diamond for a tree
                if grid[center_row][right] // East
                    && grid[bottom][center_col] // South
                    && grid[center_row][left] // West
                {
                    unique_squares.insert(Square { top, left, size, is_rotated: true });
                }
            }
        }
    }

    return unique_squares.len().try_into().unwrap();
}


fn parse_grid(input_lines: &[String]) -> Vec<Vec<bool>> {
    input_lines
        .iter()
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '#' => true,
                    '.' => false,
                    other => panic!("unexpected grid character: {other}"),
                })
                .collect()
        })
        .collect()
}

pub fn day3_part1(input_lines: &[String]) -> i64 {
    let grid = parse_grid(input_lines);
    let squares = find_squares(&grid);

    return squares.len().try_into().unwrap();
}


pub fn day3_part2(input_lines: &[String]) -> i64 {
    let grid = parse_grid(input_lines);
    return num_squares_including_diamonds(&grid);
}