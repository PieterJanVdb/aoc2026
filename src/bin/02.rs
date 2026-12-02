use std::iter::once;

use itertools::Itertools;

advent_of_code::solution!(2);

fn parse(input: &str) -> impl Iterator<Item = u8> {
    input.trim().chars().map(index)
}

fn index(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(a: u8, b: u8) -> u8 {
    (if a >= b { b + 6 } else { b }) - a
}

pub fn part_one(input: &str) -> Option<u64> {
    let dist = once(0)
        .chain(parse(input))
        .tuple_windows()
        .map(|(a, b)| distance(a, b) as u64)
        .sum();

    Some(dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = parse(input).counts();
    let mut pos: u8 = 0;
    let mut total: u64 = 0;

    while let Some(&key) = counts.keys().max_by_key(|&&c| distance(pos, c)) {
        total += distance(pos, key) as u64;
        pos = key;

        let n = counts.get_mut(&key).unwrap();
        *n -= 1;
        if *n == 0 {
            counts.remove(&key);
        }
    }

    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }
}
