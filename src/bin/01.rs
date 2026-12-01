use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

fn solve<K: Ord>(input: &str, key: impl Fn(usize) -> K) -> u64 {
    let mut freq: Vec<(&str, usize)> = input
        .lines()
        .fold(HashMap::new(), |mut map, line| {
            *map.entry(line).or_insert(1) += 1;
            map
        })
        .into_iter()
        .collect();

    freq.sort_unstable_by_key(|f| key(f.1));

    freq.iter()
        .take(3)
        .map(|e| e.0.parse::<u64>().unwrap())
        .product()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(solve(input, Reverse))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(solve(input, |c| c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
