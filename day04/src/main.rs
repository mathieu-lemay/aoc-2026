use std::fmt::Display;
use std::time::Instant;

use aoc_common::{format_duration, get_input, tracing_init};
use itertools::Itertools;
use tracing::debug;

fn main() {
    tracing_init();

    let input = get_input("day04.txt");

    let start = Instant::now();

    let (r1, r2) = solve(input.as_slice());

    let t = start.elapsed().as_nanos();

    println!("Part 1: {}", r1);
    println!("Part 2: {}", r2);
    println!("Duration: {}", format_duration(t));
}

#[tracing::instrument(skip_all)]
fn solve(input: &[String]) -> (impl Display, impl Display) {
    let p1 = get_total_instructions(input);
    let p2 = get_merged_instructions(input);

    (p1, p2)
}

#[tracing::instrument(skip_all)]
fn get_total_instructions(input: &[String]) -> usize {
    input.iter().map(|b| get_min_instructions(b.as_str())).sum()
}

#[tracing::instrument(skip_all)]
fn get_merged_instructions(input: &[String]) -> usize {
    let barcode = input.iter().fold(String::new(), |a, s| a + s);

    get_min_instructions(&barcode)
}

fn get_min_instructions(barcode: &str) -> usize {
    if barcode.chars().filter(|&c| c != '?').counts().len() < 2 {
        debug!(
            barcode = barcode,
            "At most 1 distinct non-placeholder color."
        );
        return 1;
    }

    let max = barcode.len();

    for n in 2..max {
        let mut valid = true;

        for idx in 0..n {
            let counts = barcode
                .chars()
                .skip(idx)
                .step_by(n)
                .filter(|&c| c != '?')
                .counts();
            if counts.len() > 1 {
                debug!(
                    barcode = barcode,
                    "With seq of {}, starting at {}, more than one distinct non-placeholder color found: {:?}.",
                    n,
                    idx,
                    counts
                );
                valid = false;
                break;
            }
        }

        if valid {
            debug!(barcode = barcode, "Can be printed with seq of {}.", n,);
            return n;
        }
    }

    max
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
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
            ",
        )
    }

    #[fixture]
    fn puzzle_input() -> Vec<String> {
        get_input("day04.txt")
    }

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case(
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16
    )]
    #[traced_test]
    fn test_get_min_instructions(#[case] barcode: &str, #[case] expected: usize) {
        let res = get_min_instructions(barcode);

        assert_eq!(res, expected);
    }

    #[rstest]
    #[traced_test]
    fn test_p1() {
        let input = parse_test_input(
            "
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
            ",
        );
        let res = get_total_instructions(&input);

        assert_eq!(res, 16);
    }

    #[rstest]
    #[traced_test]
    fn test_p1_full_input(puzzle_input: Vec<String>) {
        let res = get_total_instructions(&puzzle_input);

        assert_eq!(res, 7823);
    }

    #[rstest]
    fn test_p2() {
        let input = parse_test_input(
            "
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
            ",
        );
        let res = get_merged_instructions(&input);

        assert_eq!(res, 16);
    }

    #[rstest]
    fn test_p2_full_input(puzzle_input: Vec<String>) {
        let res = get_merged_instructions(&puzzle_input);

        assert_eq!(res, 1803);
    }
}
