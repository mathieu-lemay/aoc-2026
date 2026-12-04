use std::fmt::{Display, Formatter};
use std::time::Instant;

use aoc_common::grid::Grid;
use aoc_common::{Point, format_duration, get_input, tracing_init};
use tracing::debug;

fn main() {
    tracing_init();

    let input = get_input("day03.txt");

    let start = Instant::now();

    let (r1, r2) = solve(input.as_slice());

    let t = start.elapsed().as_nanos();

    println!("Part 1: {}", r1);
    println!("Part 2: {}", r2);
    println!("Duration: {}", format_duration(t));
}

#[tracing::instrument(skip_all)]
fn solve(input: &[String]) -> (impl Display, impl Display) {
    let grid: Grid<Element> = Grid::from_input(input).expect("invalid grid");

    let p1 = count_squares(&grid);
    let p2 = count_rotated_squares(&grid);

    (p1, p2)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Element {
    Empty,
    Tree,
}

impl Display for Element {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&format!("{:?}", self), f)
    }
}

impl TryFrom<char> for Element {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Element::Empty),
            '#' => Ok(Element::Tree),
            _ => Err(format!("Invalid value: {}", value)),
        }
    }
}

impl From<Element> for char {
    fn from(value: Element) -> Self {
        match value {
            Element::Empty => '.',
            Element::Tree => '#',
        }
    }
}

#[tracing::instrument(skip_all)]
fn count_squares(grid: &Grid<Element>) -> u64 {
    let mut c = 0;

    for y in 0..(grid.height - 1) {
        for x in 0..(grid.width - 1) {
            let p = Point::new(x, y);
            let elem = grid.get(&p);
            if elem != Element::Tree {
                continue;
            }

            let max_size = (grid.height - y).min(grid.width - x);
            for i in 1..max_size {
                if grid.get(&Point::new(x + i, y)) != Element::Tree {
                    continue;
                }
                if grid.get(&Point::new(x, y + i)) != Element::Tree {
                    continue;
                }
                if grid.get(&Point::new(x + i, y + i)) != Element::Tree {
                    continue;
                }

                c += 1
            }
        }
    }

    c
}

#[tracing::instrument(skip_all)]
fn count_rotated_squares(grid: &Grid<Element>) -> u64 {
    let mut c = 0;

    for y in 0..(grid.height - 1) {
        for x in 0..(grid.width - 1) {
            let p = Point::new(x, y);
            let elem = grid.get(&p);
            if elem != Element::Tree {
                continue;
            }

            debug!("Found tree at {}", p);

            for yp in y..(grid.height - 1) {
                for xp in x..grid.width {
                    let pp = Point::new(xp, yp);
                    if pp == p {
                        continue;
                    }

                    if grid.get(&pp) != Element::Tree {
                        continue;
                    }

                    debug!("Found matching tree at {}", pp);

                    let dx = xp - x;
                    let dy = yp - y;

                    if dy <= xp
                        && grid.try_get(&Point::new(xp - dy, yp + dx)) != Some(Element::Tree)
                    {
                        continue;
                    }

                    if dy <= x && grid.try_get(&Point::new(x - dy, y + dx)) != Some(Element::Tree) {
                        continue;
                    }

                    c += 1
                }
            }
        }
    }

    c
}

#[cfg(test)]
mod tests {
    use aoc_common::parse_test_input;
    use rstest::{fixture, rstest};

    use super::*;

    #[fixture]
    fn puzzle_input() -> Vec<String> {
        get_input("day03.txt")
    }

    #[rstest]
    #[case(
        "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        ",
        1
    )]
    #[case(
        "
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
        ",
        2
    )]
    #[case(
        "
        .##..
        .##.#
        .....
        #.##.
        ..##.
        ",
        2
    )]
    #[case(
        "
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
        ",
        5
    )]
    #[case(
        "
        #####
        #####
        #####
        #####
        #####
        ",
        30
    )]
    fn test_p1(#[case] input: String, #[case] expected: u64) {
        let grid: Grid<Element> =
            Grid::from_input(&parse_test_input(&input)).expect("invalid grid");

        let res = count_squares(&grid);

        assert_eq!(res, expected);
    }

    #[rstest]
    fn test_p1_full_input(puzzle_input: Vec<String>) {
        let grid: Grid<Element> = Grid::from_input(&puzzle_input).expect("invalid grid");

        let res = count_squares(&grid);

        assert_eq!(res, 314);
    }

    #[rstest]
    #[case(
        "
        #...#
        .....
        .....
        .....
        #...#
        ",
        1
    )]
    #[case(
        "
        .#...
        ....#
        .....
        #....
        ...#.
        ",
        1
    )]
    #[case(
        "
        ..#..
        .....
        #...#
        .....
        ..#..
        ",
        1
    )]
    #[case(
        "
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
        ",
        1
    )]
    #[case(
        "
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
        ",
        6
    )]
    #[case(
        "
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
        ",
        6
    )]
    fn test_p2(#[case] input: String, #[case] expected: u64) {
        let grid: Grid<Element> =
            Grid::from_input(&parse_test_input(&input)).expect("invalid grid");

        let res = count_rotated_squares(&grid);

        assert_eq!(res, expected);
    }

    #[rstest]
    fn test_p2_full_input(puzzle_input: Vec<String>) {
        let grid: Grid<Element> = Grid::from_input(&puzzle_input).expect("invalid grid");

        let res = count_rotated_squares(&grid);

        assert_eq!(res, 1);
    }
}
