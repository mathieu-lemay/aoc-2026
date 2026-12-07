use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;
use std::time::Instant;

use aoc_common::{Point, format_duration, get_input, tracing_init};
use itertools::Itertools;
use regex::Regex;
use tracing::{debug, info};

static RE_FIXED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("([A-Z]+) is at ([0-9]+),([0-9]+)").unwrap());
static RE_RELATIVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("([A-Z]+) is ([+-][0-9]+),([+-][0-9]+) from ([A-Z]+)").unwrap());
static RE_BETWEEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap());

fn main() {
    tracing_init();

    let input = get_input("day07.txt");

    let start = Instant::now();

    let (r1, r2) = solve(input.as_slice());

    let t = start.elapsed().as_nanos();

    println!("Part 1: {}", r1);
    println!("Part 2: {}", r2);
    println!("Duration: {}", format_duration(t));
}

#[tracing::instrument(skip_all)]
fn solve(input: &[String]) -> (impl Display, impl Display) {
    let positions = input
        .iter()
        .map(|v| Instruction::from(v.as_str()))
        .collect_vec();

    let p1 = get_shovel_position(&positions);
    let p2 = get_x(&positions);

    (p1, p2)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    Fixed(String, Point<i64>),
    Relative(String, Point<i64>, String),
    Between(String, String, String),
}

impl<'a> Instruction {
    fn name(&'a self) -> &'a str {
        match self {
            Instruction::Fixed(n, _) => n,
            Instruction::Relative(n, _, _) => n,
            Instruction::Between(n, _, _) => n,
        }
        .as_str()
    }
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        if let Some(cap) = RE_FIXED.captures(value) {
            let name = cap[1].to_string();
            let x = cap[2].parse::<i64>().unwrap();
            let y = cap[3].parse::<i64>().unwrap();

            Instruction::Fixed(name, Point::new(x, y))
        } else if let Some(cap) = RE_RELATIVE.captures(value) {
            let name = cap[1].to_string();
            let x = cap[2].parse::<i64>().unwrap();
            let y = cap[3].parse::<i64>().unwrap();
            let other = cap[4].to_string();

            Instruction::Relative(name, Point::new(x, y), other)
        } else if let Some(cap) = RE_BETWEEN.captures(value) {
            let name = cap[1].to_string();
            let a = cap[2].to_string();
            let b = cap[3].to_string();

            Instruction::Between(name, a, b)
        } else {
            panic!("Invalid position: {}", value);
        }
    }
}

#[tracing::instrument(skip_all)]
fn get_shovel_position(input: &[Instruction]) -> Point<i64> {
    let mut known = HashMap::new();

    for p in input {
        if let Instruction::Fixed(n, pt) = p {
            known.insert(n.clone(), pt.clone());
        }
    }

    loop {
        let remaining = input
            .iter()
            .filter(|p| !known.contains_key(p.name()))
            .collect_vec();

        if remaining.is_empty() {
            panic!("No points remaining");
        }

        debug!("There are {} remaining positions", remaining.len());
        debug!("Known positions are: {:?}", known);

        let mut c = 0;
        for r in &remaining {
            debug!("Checking {:?}", r);

            if let Some(p) = compute_position(r, &known) {
                known.insert(r.name().to_string(), p);

                break;
            }

            c += 1;
        }

        if let Some(p) = known.get("SHOVEL") {
            return p.clone();
        }

        if c == remaining.len() {
            panic!("No matches in this loop")
        }
    }
}

#[tracing::instrument(skip_all)]
fn get_x(input: &[Instruction]) -> Point<i64> {
    let mut known = HashMap::new();

    for p in input {
        if let Instruction::Fixed(n, pt) = p {
            known.insert(n.clone(), pt.clone());
        }
    }

    'outer: loop {
        let remaining = input
            .iter()
            .filter(|p| !known.contains_key(p.name()))
            .collect_vec();

        if remaining.is_empty() {
            break;
        }

        debug!("There are {} remaining positions", remaining.len());
        debug!("Known positions are: {:?}", known);

        let mut c = 0;
        for r in &remaining {
            debug!("Checking {:?}", r);

            if let Some(p) = compute_position(r, &known) {
                known.insert(r.name().to_string(), p);

                continue 'outer;
            }

            c += 1;
        }

        if c == remaining.len() {
            break;
        }
    }

    info!("All {} valid positions found", known.len());
    for (n, p) in known.iter() {
        debug!("{} => {}", n, p);
    }

    Point { x: 0, y: 0 }
}

fn compute_position(
    instr: &Instruction,
    known: &HashMap<String, Point<i64>>,
) -> Option<Point<i64>> {
    debug!("Checking {:?}", instr);

    match instr {
        Instruction::Relative(n, p, t) => {
            let other = match known.get(t) {
                Some(o) => o,
                None => {
                    return None;
                }
            };

            debug!("Found relative {} at {:?}", t, other);

            let x = other.x + p.x;
            let y = other.y + p.y;
            let p = Point { x, y };

            debug!("{} is at {}", n, p);

            Some(p)
        }
        Instruction::Between(n, a, b) => {
            let a = match known.get(a) {
                Some(o) => o,
                None => {
                    return None;
                }
            };
            let b = match known.get(b) {
                Some(o) => o,
                None => {
                    return None;
                }
            };

            let x = (a.x + b.x) / 2;
            let y = (a.y + b.y) / 2;
            let p = Point { x, y };

            debug!("{} is at {}", n, p);

            Some(p)
        }
        _ => {
            panic!("Invalid remaining position: {:?}", instr);
        }
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::{Point, parse_test_input};
    use rstest::{fixture, rstest};
    use tracing_test::traced_test;

    use super::*;

    #[fixture]
    fn test_input() -> Vec<String> {
        parse_test_input(
            "
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        ",
        )
    }

    #[fixture]
    fn puzzle_input() -> Vec<String> {
        get_input("day07.txt")
    }

    #[rstest]
    #[case(
        "A is at 10606,13707",
        Instruction::Fixed(String::from("A"), Point::new(10606, 13707))
    )]
    #[case("B is +17,-161 from A", Instruction::Relative(String::from("B"), Point::new(17,-161), String::from("A")))]
    #[case("C is -91,+60 from D", Instruction::Relative(String::from("C"), Point::new(-91,60), String::from("D")))]
    #[case(
        "E is at 10379,13888",
        Instruction::Fixed(String::from("E"), Point::new(10379, 13888))
    )]
    #[case(
        "G is +0,-0 from H",
        Instruction::Relative(String::from("G"), Point::new(0, 0), String::from("H"))
    )]
    #[case(
        "SHOVEL is between F and C",
        Instruction::Between(String::from("SHOVEL"), String::from("F"), String::from("C"))
    )]
    #[case(
        "F is at 9960,13817",
        Instruction::Fixed(String::from("F"), Point::new(9960, 13817))
    )]
    #[case(
        "D is between E and B",
        Instruction::Between(String::from("D"), String::from("E"), String::from("B"))
    )]
    fn test_parse_instruction(#[case] input: String, #[case] expected: Instruction) {
        let res = Instruction::from(input.as_str());

        assert_eq!(res, expected);
    }

    #[rstest]
    fn test_p1(test_input: Vec<String>) {
        let positions = test_input
            .iter()
            .map(|v| Instruction::from(v.as_str()))
            .collect_vec();
        let res = get_shovel_position(&positions);

        assert_eq!(res, Point::new(10185, 13797));
    }

    #[rstest]
    fn test_p1_full_input(puzzle_input: Vec<String>) {
        let positions = puzzle_input
            .iter()
            .map(|v| Instruction::from(v.as_str()))
            .collect_vec();
        let res = get_shovel_position(&positions);

        assert_eq!(res, Point::new(17845, 13930));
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
