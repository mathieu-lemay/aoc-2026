use std::fmt::Display;
use std::time::Instant;

use aoc_common::{format_duration, get_input_as_int, tracing_init};
use itertools::Itertools;

fn main() {
    tracing_init();

    let input: Vec<u64> = get_input_as_int("day01.txt");

    let start = Instant::now();

    let (r1, r2) = solve(input.as_slice());

    let t = start.elapsed().as_nanos();

    println!("Part 1: {}", r1);
    println!("Part 2: {}", r2);
    println!("Duration: {}", format_duration(t));
}

#[tracing::instrument(skip_all)]
fn solve(input: &[u64]) -> (impl Display, impl Display) {
    let ordered = get_values_by_count(input);

    let p1 = find_most_common(&ordered);
    let p2 = find_least_common(&ordered);

    (p1, p2)
}

fn get_values_by_count(input: &[u64]) -> Vec<u64> {
    input
        .iter()
        .counts()
        .into_iter()
        .sorted_by(|a, b| Ord::cmp(&a.1, &b.1))
        .map(|(k, _)| *k)
        .collect_vec()
}

fn find_most_common(input: &[u64]) -> u64 {
    input.iter().rev().take(3).product()
}

fn find_least_common(input: &[u64]) -> u64 {
    input.iter().take(3).product()
}

#[cfg(test)]
mod tests {
    use aoc_common::parse_test_input_as_int;
    use rstest::{fixture, rstest};

    use super::*;

    #[fixture]
    fn test_input() -> Vec<u64> {
        parse_test_input_as_int(
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        )
    }

    #[fixture]
    fn puzzle_input() -> Vec<u64> {
        get_input_as_int("day01.txt")
    }

    #[rstest]
    fn test_p1(test_input: Vec<u64>) {
        let ordered = get_values_by_count(&test_input);
        let res = find_most_common(&ordered);

        assert_eq!(res, 186276);
    }

    #[rstest]
    fn test_p1_full_input(puzzle_input: Vec<u64>) {
        let ordered = get_values_by_count(&puzzle_input);
        let res = find_most_common(&ordered);

        assert_eq!(res, 20065374);
    }

    #[rstest]
    fn test_p2(test_input: Vec<u64>) {
        let ordered = get_values_by_count(&test_input);
        let res = find_least_common(&ordered);

        assert_eq!(res, 193050);
    }

    #[rstest]
    fn test_p2_full_input(puzzle_input: Vec<u64>) {
        let ordered = get_values_by_count(&puzzle_input);
        let res = find_least_common(&ordered);

        assert_eq!(res, 226130328);
    }
}
