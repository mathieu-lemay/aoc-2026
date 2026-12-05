use std::collections::HashSet;
use std::fmt::Display;
use std::time::Instant;

use aoc_common::{format_duration, get_input_as_string, tracing_init};
use itertools::iproduct;

fn main() {
    tracing_init();

    let input = get_input_as_string("day05.txt");

    let start = Instant::now();

    let (r1, r2) = solve(input);

    let t = start.elapsed().as_nanos();

    println!("Part 1: {}", r1);
    println!("Part 2: {}", r2);
    println!("Duration: {}", format_duration(t));
}

#[tracing::instrument(skip_all)]
fn solve(input: String) -> (impl Display, impl Display) {
    let instrs = parse_instructions(&input).unwrap();

    let p1 = get_sum_of_three_digit_values(&instrs);
    let p2 = get_sum_of_four_digit_values(&instrs);

    (p1, p2)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    Set(u64),
    Mul(u64),
    Div(u64),
    Switch(u64, u64),
    Oct,
    Bksp,
}

fn parse_instructions(instrs: &str) -> Result<Vec<Instruction>, String> {
    instrs
        .split(' ')
        .filter_map(|i| {
            if !i.is_empty() {
                Some(parse_instruction(i))
            } else {
                None
            }
        })
        .collect::<Result<Vec<Instruction>, String>>()
}

fn parse_instruction(instr: &str) -> Result<Instruction, String> {
    let i = &instr[1..instr.len() - 1];

    if i.len() == 1 {
        return i
            .parse::<u64>()
            .map(Instruction::Set)
            .map_err(|e| e.to_string());
    }

    if i == "oct" {
        return Ok(Instruction::Oct);
    }

    if i == "bksp" {
        return Ok(Instruction::Bksp);
    }

    if let Some(s) = i.strip_prefix("*") {
        return s
            .parse::<u64>()
            .map(Instruction::Mul)
            .map_err(|e| e.to_string());
    }

    if let Some(s) = i.strip_prefix("/") {
        return s
            .parse::<u64>()
            .map(Instruction::Div)
            .map_err(|e| e.to_string());
    }

    if let Some((a, b)) = i.split_once("->") {
        let a = a.parse::<u64>().map_err(|e| e.to_string())?;

        let b = b.parse::<u64>().map_err(|e| e.to_string())?;

        return Ok(Instruction::Switch(a, b));
    }

    Err(format!("Invalid instruction: {}", instr))
}

#[tracing::instrument(skip_all)]
fn get_sum_of_three_digit_values(instrs: &[Instruction]) -> u64 {
    let mut values: HashSet<u64> = HashSet::new();
    let zipper = iproduct!(instrs, instrs, instrs);

    for (a, b, c) in zipper {
        let seq = vec![a.clone(), b.clone(), c.clone()];

        let n = execute_sequence(&seq);
        values.insert(n);
    }

    values.iter().sum()
}

#[tracing::instrument(skip_all)]
fn get_sum_of_four_digit_values(instrs: &[Instruction]) -> u64 {
    let mut values: HashSet<u64> = HashSet::new();

    for i in instrs {
        exec(instrs, &mut values, i, 0);
    }

    values.iter().sum()
}

fn exec(instrs: &[Instruction], values: &mut HashSet<u64>, i: &Instruction, acc: u64) {
    values.insert(acc);

    let n = execute_instruction(acc, i);
    // We pressed a button.
    //   Back to 0: No point in going on further with this sequence
    //   Over 9999: The microwave keeps the current value, we can stop this sequence
    if n == 0 || n > 9999 {
        return;
    }

    // If we've already seen this value, it means we already visited that route. Stop here.
    if values.contains(&(n)) {
        return;
    }

    for i in instrs {
        exec(instrs, values, i, n);
    }
}

fn execute_sequence(instructions: &[Instruction]) -> u64 {
    let mut val = 0;

    for i in instructions {
        val = execute_instruction(val, i);
    }

    val
}

#[inline]
fn execute_instruction(v: u64, i: &Instruction) -> u64 {
    match i {
        Instruction::Set(n) => v * 10 + *n,
        Instruction::Mul(n) => v * *n,
        Instruction::Div(n) => v / *n,
        Instruction::Switch(a, b) => v
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Instruction::Oct => format!("{:o}", v).parse::<u64>().unwrap(),
        Instruction::Bksp => v / 10,
    }
}

#[cfg(test)]
mod tests {
    use aoc_common::{get_input_as_string, parse_test_input_as_string};
    use rstest::{fixture, rstest};
    use tracing_test::traced_test;

    use super::*;

    #[fixture]
    fn test_input() -> String {
        parse_test_input_as_string("[9] [*9] [/2] [1->9] [oct] [bksp]")
    }

    #[fixture]
    fn puzzle_input() -> String {
        get_input_as_string("day05.txt")
    }

    #[rstest]
    #[case("[9]", Instruction::Set(9))]
    #[case("[*9]", Instruction::Mul(9))]
    #[case("[/2]", Instruction::Div(2))]
    #[case("[1->9]", Instruction::Switch(1, 9))]
    #[case("[oct]", Instruction::Oct)]
    #[case("[bksp]", Instruction::Bksp)]
    fn test_parse_instruction(#[case] instr: &str, #[case] expected: Instruction) {
        let res = parse_instruction(instr).unwrap();

        assert_eq!(res, expected);
    }

    #[rstest]
    #[case("", 0)]
    #[case("[9] [oct] [bksp]", 1)]
    #[case("[9] [/2] [/2]", 2)]
    #[case("[9] [/2]", 4)]
    #[case("[9] [oct] [/2]", 5)]
    #[case("[9] [*9] [bksp]", 8)]
    #[case("[9]", 9)]
    #[case("[9] [oct]", 11)]
    #[case("[9] [oct] [oct]", 13)]
    #[case("[9] [/2] [*9]", 36)]
    #[case("[9] [*9] [/2]", 40)]
    #[case("[9] [9] [/2]", 49)]
    #[case("[9] [*9]", 81)]
    #[case("[9] [*9] [1->9]", 89)]
    #[case("[9] [9]", 99)]
    #[case("[9] [oct] [9]", 119)]
    #[case("[9] [*9] [oct]", 121)]
    #[case("[9] [9] [oct]", 143)]
    #[case("[9] [*9] [*9]", 729)]
    #[case("[9] [*9] [9]", 819)]
    #[case("[9] [9] [*9]", 891)]
    #[case("[9] [9] [9]", 999)]
    #[traced_test]
    fn test_execute_sequence(#[case] input: &str, #[case] expected: u64) {
        let instrs = parse_instructions(input).unwrap();
        let res = execute_sequence(&instrs);

        assert_eq!(res, expected, "expected {} -> {}", input, expected);
    }

    #[rstest]
    fn test_p1(test_input: String) {
        let instrs = parse_instructions(&test_input).unwrap();
        let res = get_sum_of_three_digit_values(&instrs);

        assert_eq!(res, 4268);
    }

    #[rstest]
    fn test_p1_full_input(puzzle_input: String) {
        let instrs = parse_instructions(&puzzle_input).unwrap();
        let res = get_sum_of_three_digit_values(&instrs);

        assert_eq!(res, 24972);
    }

    #[rstest]
    fn test_p2(test_input: String) {
        let instrs = parse_instructions(&test_input).unwrap();
        let res = get_sum_of_four_digit_values(&instrs);

        assert_eq!(res, 35332647);
    }

    #[rstest]
    fn test_p2_full_input(puzzle_input: String) {
        let instrs = parse_instructions(&puzzle_input).unwrap();
        let res = get_sum_of_four_digit_values(&instrs);

        assert_eq!(res, 38828852);
    }
}
