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

fn shortest(from: usize, to: usize, grid: &Grid) -> Option<u32> {
    let mut visited = HashSet::from([from]);
    let mut queue = VecDeque::from([(from, 0)]);

    while let Some((node, dist)) = queue.pop_front() {
        if node == to {
            return Some(dist);
        }

        for &neighbour in &grid[&node] {
            if visited.insert(neighbour) {
                queue.push_back((neighbour, dist + 1));
            }
        }
    }

    None
}

fn apply((swap, s1, s2): (bool, i64, i64), (a, b): (i64, i64)) -> (i64, i64) {
    let (a, b) = if swap { (b, a) } else { (a, b) };
    (s1 * a, s2 * b)
}

fn sub((a, b): (i64, i64), (c, d): (i64, i64)) -> (i64, i64) {
    (a - c, b - d)
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse(input);

    let center = grid
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 4)
        .min_by_key(|&(&node, _)| eccentricity(node, &grid))
        .map(|(&node, _)| node)
        .unwrap();

    Some(center as u64)
}

pub fn part_two(input: &str) -> Option<String> {
    let grid = parse(input);

    let corners: Vec<usize> = grid
        .iter()
        .filter(|&(_, neighbours)| neighbours.len() == 2)
        .map(|(&cell, _)| cell)
        .collect();

    let c1 = corners[0];

    let (c2, w) = corners[1..]
        .iter()
        .copied()
        .map(|c| (c, shortest(c1, c, &grid).unwrap()))
        .min_by_key(|&(_, dist)| dist)?;

    let coords: HashMap<usize, (i64, i64)> = grid
        .keys()
        .map(|&node| {
            let p = shortest(c1, node, &grid).unwrap();
            let q = shortest(c2, node, &grid).unwrap();
            let x = (p + w - q) / 2;
            let y = p - x;
            (node, (x as i64, y as i64))
        })
        .collect();

    let triangle = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let (node0, real0) = triangle[0];
    let local0 = coords[&node0];

    let orientation = [false, true]
        .into_iter()
        .flat_map(|swap| {
            [1, -1]
                .into_iter()
                .flat_map(move |s1| [1, -1].into_iter().map(move |s2| (swap, s1, s2)))
        })
        .find(|&o| {
            triangle[1..]
                .iter()
                .all(|&(node, real)| apply(o, sub(coords[&node], local0)) == sub(real, real0))
        })?;

    let (dx, dy) = apply(orientation, sub(coords[&2026], local0));
    let target = (real0.0 + dx, real0.1 + dy);

    Some(format!("{target:?}"))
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
        assert_eq!(result, Some("(12, 22)".to_string()));
    }
}
