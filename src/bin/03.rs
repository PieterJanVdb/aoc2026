advent_of_code::solution!(3);

type Tree = (usize, usize);

struct Map {
    grid: Vec<bool>,
    trees: Vec<Tree>,
    width: usize,
    max_row: usize,
    max_col: usize,
}

impl Map {
    fn is_tree(&self, (row, col): Tree) -> bool {
        self.grid[row * self.width + col]
    }
}

fn parse(input: &str) -> Map {
    let lines: Vec<&str> = input.lines().collect();
    let width = lines[0].len();

    let grid: Vec<bool> = lines
        .iter()
        .flat_map(|line| line.bytes().map(|b| b == b'#'))
        .collect();

    let trees = (0..grid.len())
        .filter(|&i| grid[i])
        .map(|i| (i / width, i % width))
        .collect();

    Map {
        grid,
        trees,
        width,
        max_row: lines.len() - 1,
        max_col: width - 1,
    }
}

fn is_square(origin: Tree, side: usize, rotation: usize, map: &Map) -> bool {
    let (row, col) = origin;
    map.is_tree((row + rotation, col + side))
        && map.is_tree((row + side, col + side - rotation))
        && map.is_tree((row + side - rotation, col))
}

fn count_squares(tree: Tree, map: &Map, rotate: bool) -> usize {
    if tree.0 >= map.max_row || tree.1 >= map.max_col {
        return 0;
    }

    let max_rotation = if rotate { tree.1 } else { 0 };
    let max_side_rows = map.max_row - tree.0;

    (0..=max_rotation)
        .map(|rotation| {
            let origin = (tree.0, tree.1 - rotation);
            let max_side = (map.max_col - origin.1).min(max_side_rows);
            (rotation + 1..=max_side)
                .filter(|&side| is_square(origin, side, rotation, map))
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
