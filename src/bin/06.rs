use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

type Grid = HashMap<usize, HashSet<usize>>;

fn parse(input: &str) -> Grid {
    let mut grid = Grid::new();

    for line in input.lines() {
        let (from, rest) = line.split_once('-').unwrap();
        let from: usize = from.parse().unwrap();
        grid.entry(from).or_default();

        for to in rest.split(',') {
            let to: usize = to.parse().unwrap();
            grid.entry(from).or_default().insert(to);
            grid.entry(to).or_default().insert(from);
        }
    }

    grid
}

fn eccentricity(from: usize, grid: &Grid) -> u32 {
    let mut visited = HashSet::from([from]);
    let mut queue = VecDeque::from([(from, 0)]);
    let mut farthest = 0;

    while let Some((node, dist)) = queue.pop_front() {
        farthest = dist;

        for &neighbour in &grid[&node] {
            if visited.insert(neighbour) {
                queue.push_back((neighbour, dist + 1));
            }
        }
    }

    farthest
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse(input);

    let center = grid
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 4)
        .min_by_key(|&(&node, _)| eccentricity(node, &grid))
        .unwrap()
        .0
        .to_owned();

    Some(center as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
