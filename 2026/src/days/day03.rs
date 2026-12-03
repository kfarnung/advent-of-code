pub fn part1(contents: &str) -> i64 {
    let grid = parse_grid(contents);
    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '#' {
                count += count_squares(&grid, y, x, false)
            }
        }
    }
    count
}

pub fn part2(contents: &str) -> i64 {
    let grid = parse_grid(contents);
    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '#' {
                count += count_squares(&grid, y, x, true)
            }
        }
    }
    count
}

fn parse_grid(contents: &str) -> Vec<Vec<char>> {
    contents
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn count_squares(grid: &[Vec<char>], y: usize, x: usize, rotated: bool) -> i64 {
    let mut count = 0;
    for dy in 0..grid.len() - y {
        for dx in 1..grid[y].len() - x {
            if check_cell(grid, y, x, dy as isize, dx as isize)
                && check_cell(grid, y, x, dx as isize, -(dy as isize))
                && check_cell(
                    grid,
                    y,
                    x,
                    dy as isize + dx as isize,
                    dx as isize - dy as isize,
                )
            {
                count += 1;
            }
        }

        if !rotated {
            break;
        }
    }
    count
}

fn check_cell(grid: &[Vec<char>], y: usize, x: usize, dy: isize, dx: isize) -> bool {
    let new_y = y as isize + dy;
    let new_x = x as isize + dx;
    new_y >= 0
        && new_x >= 0
        && (new_y as usize) < grid.len()
        && (new_x as usize) < grid[new_y as usize].len()
        && grid[new_y as usize][new_x as usize] == '#'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let grids = vec![
            (vec!["#...#", ".....", ".....", ".....", "#...#"], 1),
            (vec![".#..#", ".....", ".....", ".#..#", "....."], 1),
            (vec![".....", ".....", ".##..", ".##..", "....."], 1),
            (vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 1),
            (vec!["#..#", ".##.", ".##.", "#..#"], 2),
            (vec!["#...#", ".....", "..#.#", ".....", "#.#.#"], 2),
            (
                vec![
                    "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
                ],
                2,
            ),
            (vec![".##..", ".##.#", ".....", "#.##.", "..##."], 2),
            (vec!["#.#.#", ".....", "#.#.#", ".....", "#.#.#"], 5),
            (vec!["#####", "#####", "#####", "#####", "#####"], 30),
        ];

        for (lines, expected) in grids {
            assert_eq!(
                part1(&lines.join("\n")),
                expected,
                "Failed on grid: {:?}",
                lines
            );
        }
    }

    #[test]
    fn test_part2() {
        let grids = vec![
            (vec!["#...#", ".....", ".....", ".....", "#...#"], 1),
            (vec![".#...", "....#", ".....", "#....", "...#."], 1),
            (vec!["..#..", ".....", "#...#", ".....", "..#.."], 1),
            (
                vec![
                    "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
                ],
                1,
            ),
            (
                vec![
                    "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
                ],
                6,
            ),
            (
                vec![
                    "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
                ],
                6,
            ),
            (vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 5),
            (
                vec![
                    "#######", "#######", "#######", "#######", "#######", "#######", "#######",
                ],
                196,
            ),
        ];

        for (lines, expected) in grids {
            println!("Testing grid: {:?}", lines);
            assert_eq!(
                part2(&lines.join("\n")),
                expected,
                "Failed on grid: {:?}",
                lines
            );
        }
    }
}
