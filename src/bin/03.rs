use std::collections::HashSet;

advent_of_code::solution!(3);

type Tree = (usize, usize);

struct Map {
    trees: HashSet<Tree>,
    max_row: usize,
    max_col: usize,
}

fn parse(input: &str) -> Map {
    let mut max_row = 0;
    let mut max_col = 0;

    let trees = input
        .lines()
        .enumerate()
        .fold(HashSet::new(), |map, (row, line)| {
            max_row += 1;

            line.chars().enumerate().fold(map, |mut map, (col, cell)| {
                if row == 0 {
                    max_col += 1;
                }

                if cell == '#' {
                    map.insert((row, col));
                }

                map
            })
        });

    Map {
        trees,
        max_row: max_row - 1,
        max_col: max_col - 1,
    }
}

fn square_at(tree: Tree, trees: &HashSet<Tree>, side: usize, rotation: usize) -> bool {
    let top_right = || {
        let row = tree.0 + rotation;
        let col = tree.1 + side;
        trees.contains(&(row, col))
    };

    let bottom_right = || {
        let row = tree.0 + side;
        if let Some(col) = (tree.1 + side).checked_sub(rotation)
            && col > tree.1
        {
            trees.contains(&(row, col))
        } else {
            false
        }
    };

    let bottom_left = || {
        let col = tree.1;
        if let Some(row) = (tree.0 + side).checked_sub(rotation)
            && row > tree.0
        {
            trees.contains(&(row, col))
        } else {
            false
        }
    };

    top_right() && bottom_right() && bottom_left()
}

fn n_squares_at(tree: Tree, map: &Map) -> usize {
    if tree.0 >= map.max_row || tree.1 >= map.max_col {
        return 0;
    }

    (1..=(map.max_col - tree.1))
        .filter(|&side| square_at(tree, &map.trees, side, 0))
        .count()
}

fn n_rotating_squares_at(tree: Tree, map: &Map) -> usize {
    if tree.0 >= map.max_row || tree.1 >= map.max_col {
        return 0;
    }

    (0..=tree.1)
        .map(|rotation| {
            (1..=((map.max_col + rotation) - tree.1))
                .filter(|&side| square_at((tree.0, tree.1 - rotation), &map.trees, side, rotation))
                .count()
        })
        .sum()
}

pub fn part_one(input: &str) -> Option<u64> {
    let map = parse(input);

    let squares: usize = map.trees.iter().map(|&tree| n_squares_at(tree, &map)).sum();

    Some(squares as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let map = parse(input);

    let squares: usize = map
        .trees
        .iter()
        .map(|&tree| n_rotating_squares_at(tree, &map))
        .sum();

    Some(squares as u64)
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
