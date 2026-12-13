use std::collections::HashMap;

use nom::branch::alt;
use nom::character::complete::line_ending;
use nom::combinator::{all_consuming, opt, value};
use nom::multi::separated_list1;
use nom::{IResult, Parser, bytes::complete::tag, character::complete};

advent_of_code::solution!(11);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cmp {
    Lt,
    Gt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Condition {
    cmp: Cmp,
    value: i64,
}

impl Condition {
    fn applies(&self, acc: i64) -> bool {
        match self.cmp {
            Cmp::Lt => acc < self.value,
            Cmp::Gt => acc > self.value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

impl Op {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Op::Add(val) => acc + val,
            Op::SubFrom(val) => val - acc,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Instruction {
    op: Op,
    cond: Option<Condition>,
}

fn holds(cond: Option<Condition>, acc: i64) -> bool {
    match cond {
        None => true,
        Some(cond) => cond.applies(acc),
    }
}

fn add(input: &str) -> IResult<&str, Op> {
    let (rest, _) = tag("acc + ").parse(input)?;
    let (rest, number) = complete::i64.parse(rest)?;
    Ok((rest, Op::Add(number)))
}

fn sub_from(input: &str) -> IResult<&str, Op> {
    let (rest, number) = complete::i64.parse(input)?;
    let (rest, _) = tag(" - acc").parse(rest)?;
    Ok((rest, Op::SubFrom(number)))
}

fn condition(input: &str) -> IResult<&str, Condition> {
    let (rest, _) = tag(" if acc ").parse(input)?;
    let (rest, cmp) = alt((value(Cmp::Lt, tag("< ")), value(Cmp::Gt, tag("> ")))).parse(rest)?;
    let (rest, value) = complete::i64.parse(rest)?;
    Ok((rest, Condition { cmp, value }))
}

fn instruction(s: &str) -> IResult<&str, Instruction> {
    let (rest, _) = tag("acc = ").parse(s)?;
    let (rest, op) = alt((add, sub_from)).parse(rest)?;
    let (rest, cond) = opt(condition).parse(rest)?;
    Ok((rest, Instruction { op, cond }))
}

fn program(input: &str) -> IResult<&str, Vec<Instruction>> {
    all_consuming((separated_list1(line_ending, instruction), opt(line_ending)))
        .map(|(list, _)| list)
        .parse(input)
}

fn eval(acc: i64, instruction: &Instruction) -> i64 {
    if !holds(instruction.cond, acc) {
        return acc;
    }

    instruction.op.apply(acc)
}

pub fn part_one(input: &str) -> Option<i64> {
    let (_, program) = program(input).unwrap();
    Some(program.iter().fold(2026_i64, eval))
}

fn non_empty(lo: i64, hi: i64) -> Option<(i64, i64)> {
    (lo <= hi).then_some((lo, hi))
}

pub fn part_two(input: &str) -> Option<usize> {
    let (_, program) = program(input).unwrap();

    let mut range_map = HashMap::from([((i64::MIN / 2, i64::MAX / 2), 1_usize)]);

    for instruction in &program {
        let mut next = HashMap::new();

        for ((lo, hi), count) in range_map {
            let (taken, skipped) = match instruction.cond {
                None => (Some((lo, hi)), None),
                Some(Condition {
                    cmp: Cmp::Lt,
                    value,
                }) => (
                    non_empty(lo, hi.min(value - 1)),
                    non_empty(lo.max(value), hi),
                ),
                Some(Condition {
                    cmp: Cmp::Gt,
                    value,
                }) => (
                    non_empty(lo.max(value + 1), hi),
                    non_empty(lo, hi.min(value)),
                ),
            };

            if let Some((lo, hi)) = taken {
                let (a, b) = (instruction.op.apply(lo), instruction.op.apply(hi));
                *next.entry((a.min(b), a.max(b))).or_default() += count;
            }

            if let Some(range) = skipped {
                *next.entry(range).or_default() += count;
            }
        }

        range_map = next;
    }

    Some(
        range_map
            .into_iter()
            .filter(|&((lo, hi), _)| (lo..=hi).contains(&2026))
            .map(|(_, count)| count)
            .sum(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
