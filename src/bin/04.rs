use itertools::Itertools;

advent_of_code::solution!(4);

fn min_instructions(line: &str) -> u64 {
    let line = line.trim_matches('?').as_bytes();

    if line.is_empty() {
        return 1;
    }

    let max = line.len();

    (1..=max)
        .find(|&size| {
            (0..size).all(|start| {
                line[start..]
                    .iter()
                    .step_by(size)
                    .filter(|&&c| c != b'?')
                    .all_equal()
            })
        })
        .unwrap_or(max) as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let total: u64 = input.lines().map(min_instructions).sum();
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let total: u64 = min_instructions(&input.lines().collect::<String>());
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
