use std::collections::HashSet;

advent_of_code::solution!(3);

type Tree = (usize, usize);

struct Map {
    trees: HashSet<Tree>,
    max_row: usize,
    max_col: usize,
}

fn parse(input: &str) -> Map {
    let lines: Vec<&str> = input.lines().collect();

    let trees = lines
        .iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, cell)| cell == '#')
                .map(move |(col, _)| (row, col))
        })
        .collect();

    Map {
        trees,
        max_row: lines.len() - 1,
        max_col: lines[0].chars().count() - 1,
    }
}

fn is_square(origin: Tree, side: usize, rotation: usize, trees: &HashSet<Tree>) -> bool {
    let (row, col) = origin;
    [
        (row, col + rotation),               // top
        (row + rotation, col + side),        // right
        (row + side, col + side - rotation), // bottom
        (row + side - rotation, col),        // left
    ]
    .iter()
    .all(|corner| trees.contains(corner))
}

fn count_squares(tree: Tree, map: &Map, rotate: bool) -> usize {
    if tree.0 >= map.max_row || tree.1 >= map.max_col {
        return 0;
    }

    let max_rotation = if rotate { tree.1 } else { 0 };

    (0..=max_rotation)
        .map(|rotation| {
            let origin = (tree.0, tree.1 - rotation);
            (rotation + 1..=map.max_col - origin.1)
                .filter(|&side| is_square(origin, side, rotation, &map.trees))
                .count()
        })
        .sum()
}

fn solve(input: &str, rotate: bool) -> Option<u64> {
    let map = parse(input);
    let total: usize = map
        .trees
        .iter()
        .map(|&tree| count_squares(tree, &map, rotate))
        .sum();
    Some(total as u64)
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, false)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
