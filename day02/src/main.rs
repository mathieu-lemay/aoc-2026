use std::fmt::Display;
use std::time::Instant;

use aoc_common::{format_duration, get_input_as_string, tracing_init};

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    tracing_init();

    let input = get_input_as_string("day02.txt");

    let start = Instant::now();

    let (r1, r2) = solve(&input);

    let t = start.elapsed().as_nanos();

    println!("Part 1: {}", r1);
    println!("Part 2: {}", r2);
    println!("Duration: {}", format_duration(t));
}

#[tracing::instrument(skip_all)]
fn solve(input: &str) -> (impl Display, impl Display) {
    let p1 = get_travel_distance(input);
    let p2 = get_max_distance(input);

    (p1, p2)
}

#[tracing::instrument(skip_all)]
fn get_travel_distance(program: &str) -> usize {
    let mut dist = 0;
    let mut pos = 0;

    for i in program.chars() {
        let next = PATTERN
            .iter()
            .position(|&c| c == i)
            .expect("invalid instruction");

        let step = get_step(pos, next);

        dist += step;
        pos = next;
    }

    dist
}

#[tracing::instrument(skip_all)]
fn get_max_distance(program: &str) -> usize {
    let len = PATTERN.len();

    let mut dist = 0;
    let mut pos = 0;

    // Starting from the first char in the pattern, we loop from the end to find the next biggest
    // step.
    for i in 0..len {
        let next = (len - i) % len;
        let instr = PATTERN[next];

        let n = program.chars().filter(|&c| c == instr).count();
        if n == 0 {
            continue;
        }

        dist += (n - 1) * 6;
        dist += get_step(pos, next);

        pos = next;
    }

    dist
}

#[inline]
fn get_step(pos: usize, next: usize) -> usize {
    if pos == next {
        6
    } else if next > pos {
        next - pos
    } else {
        6 - (pos - next)
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::parse_test_input_as_string;
    use rstest::{fixture, rstest};

    use super::*;

    #[fixture]
    fn test_input() -> String {
        parse_test_input_as_string("obbvb")
    }

    #[fixture]
    fn puzzle_input() -> String {
        get_input_as_string("day02.txt")
    }

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_p1(#[case] program: &str, #[case] expected: usize) {
        assert_eq!(get_travel_distance(program), expected);
    }

    #[rstest]
    fn test_p1_full_input(puzzle_input: String) {
        assert_eq!(get_travel_distance(&puzzle_input), 3963);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_p2(#[case] program: &str, #[case] expected: usize) {
        assert_eq!(get_max_distance(program), expected);
    }

    #[rstest]
    fn test_p2_full_input(puzzle_input: String) {
        assert_eq!(get_max_distance(&puzzle_input), 6427);
    }
}
