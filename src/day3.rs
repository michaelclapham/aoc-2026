use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Square {
    top: usize,
    left: usize,
    size: usize, // 2 would be a 2x2 square
    is_rotated: bool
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

pub fn day3_part1(input_lines: &[String]) -> i64 {
    let grid = parse_grid(input_lines);
    let squares = find_squares(&grid);

    return squares.len().try_into().unwrap();
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SquareCorners {
    top_left: (usize, usize),
    top_right: (usize, usize),
    bottom_left: (usize, usize),
    bottom_right: (usize, usize),
}

fn find_squares_including_diamonds(grid: &Vec<Vec<bool>>) -> BTreeSet<SquareCorners> {
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);


    let mut unique_squares: BTreeSet<SquareCorners> = BTreeSet::new();

    for top in 0..rows {
        for left in 0..cols {

            // - Check for regular non rotated squares
            // Max size to consider
            let max_size = (rows - top).min(cols - left);

            // If top left and other 3 corners for given size have tree
            // then add tree to set.
            for size in 1..=max_size {
                let bottom = top + size - 1;
                let right = left + size - 1;

                if grid[top][left]
                    && grid[top][right]
                    && grid[bottom][left]
                    && grid[bottom][right]
                {
                    unique_squares.insert(SquareCorners {
                        top_left: (top, left),
                        top_right: (top, right),
                        bottom_left: (bottom, left),
                        bottom_right: (bottom, right)
                    });
                } else {
                    // Now consider rotated squares by looping through
                    // From 0 to max_size the location of the top,left
                    // corner of the square
                }
            }
        }
    }

    return unique_squares;
}


pub fn day3_part2(input_lines: &[String]) -> i64 {
    let grid = parse_grid(input_lines);
    let squares = find_squares_including_diamonds(&grid);
    return squares.len().try_into().unwrap();
}