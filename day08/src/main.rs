use std::fmt::Display;
use std::time::Instant;

use aoc_common::{format_duration, get_input, tracing_init};
use tracing::debug;

fn main() {
    tracing_init();

    let input = get_input("day08.txt");

    let start = Instant::now();

    let (r1, r2) = solve(input.as_slice());

    let t = start.elapsed().as_nanos();

    println!("Part 1: {}", r1);
    println!("Part 2: {}", r2);
    println!("Duration: {}", format_duration(t));
}

#[tracing::instrument(skip_all)]
fn solve(input: &[String]) -> (impl Display, impl Display) {
    let params = parse_params(input);

    let p1 = get_password(&params, 0);
    let p2 = 0;

    (p1, p2)
}

struct Params {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_params(input: &[String]) -> Params {
    if input.len() != 3 {
        panic!("Invalid input: {:?}", input);
    }

    let seed = input[0].split(": ").last().unwrap();
    let start = input[1]
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = input[2]
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    Params {
        seed: seed.to_string(),
        start,
        length,
    }
}

fn get_password(params: &Params, offset: usize) -> String {
    let seed = seed_password(params, offset);

    seed.chars()
        .skip(params.start + offset - 1)
        .take(params.length)
        .collect()
}

fn seed_password(params: &Params, offset: usize) -> String {
    let mut seed = params.seed.clone();
    let target = params.start + params.length + offset;

    debug!("Step {:02}: {}", 0, seed);

    let mut idx: usize = 0;
    while seed.len() < target {
        let ext: String = seed
            .chars()
            .skip(idx)
            .take(idx + 1)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        seed += &ext;

        idx += 1;

        debug!("Step {:02}: {}", idx, seed);
    }

    seed
}

#[cfg(test)]
mod tests {
    use aoc_common::parse_test_input;
    use rstest::{fixture, rstest};
    use tracing_test::traced_test;

    use super::*;

    #[fixture]
    fn test_input() -> Vec<String> {
        parse_test_input(
            "
            Seed: abcde
            Password start: 60
            Password length: 8
            ",
        )
    }

    #[fixture]
    fn puzzle_input() -> Vec<String> {
        get_input("day08.txt")
    }

    #[rstest]
    #[traced_test]
    fn test_p1(test_input: Vec<String>) {
        let params = parse_params(&test_input);
        let res = get_password(&params, 0);

        assert_eq!(res, "dceacbed");
    }

    #[rstest]
    #[traced_test]
    fn test_p1_full_input(puzzle_input: Vec<String>) {
        let params = parse_params(&puzzle_input);
        let res = get_password(&params, 0);

        assert_eq!(res, "fhdfgshdrwgshqhd");
    }

    #[rstest]
    fn test_p2(test_input: Vec<String>) {
        let res = 0;

        assert_eq!(res, 1);
    }

    #[rstest]
    fn test_p2_full_input(puzzle_input: Vec<String>) {
        let res = 0;

        assert_eq!(res, 1);
    }
}
