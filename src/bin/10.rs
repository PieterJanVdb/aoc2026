use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fmt,
};

use advent_of_code::common::grid::{Dir, Grid, Pos};

advent_of_code::solution!(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            _ => Err(value),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Tile::Path => '.',
            Tile::Crystal => '#',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        };
        write!(f, "{c}")
    }
}

fn parse(input: &str) -> Vec<Grid<Tile>> {
    input
        .split("\n\n")
        .map(|block| block.parse().unwrap())
        .collect()
}

fn distances_from(grid: &Grid<Tile>, start: Pos) -> HashMap<Pos, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::from([(0, start)]);

    while let Some((dist, pos)) = queue.pop_front() {
        if distances.contains_key(&pos) {
            continue;
        }

        distances.insert(pos, dist);

        for neighbour in grid.neighbours(pos) {
            if grid[neighbour] == Tile::Crystal {
                continue;
            }

            queue.push_back((dist + 1, neighbour));
        }
    }

    distances
}

fn composite_shortest_distance_from(
    grid: &Grid<Tile>,
    start_positions: Vec<Pos>,
    target_distance_maps: &[HashMap<Pos, usize>],
) -> Option<usize> {
    let mut visited: HashSet<Vec<Pos>> = HashSet::new();
    let mut queue: BinaryHeap<Reverse<(usize, usize, Vec<Pos>)>> =
        BinaryHeap::from([Reverse((0, 0, start_positions))]);

    while let Some(Reverse((_, dist, state))) = queue.pop() {
        if !visited.insert(state.clone()) {
            continue;
        }

        if state.iter().all(|&p| grid[p] == Tile::Shelter) {
            return Some(dist);
        }

        for dir in Dir::ALL {
            let next_state: Vec<Pos> = state
                .iter()
                .map(|&pos| {
                    if let Some(neighbour) = grid.step(pos, dir)
                        && grid[neighbour] != Tile::Crystal
                    {
                        neighbour
                    } else {
                        pos
                    }
                })
                .collect();

            if visited.contains(&next_state) {
                continue;
            }

            let worst_score = next_state
                .iter()
                .enumerate()
                .map(|(i, pos)| target_distance_maps[i][pos])
                .max()
                .unwrap();

            queue.push(Reverse((dist + 1 + worst_score, dist + 1, next_state)))
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<usize> {
    let result: usize = parse(input)
        .iter()
        .map(|grid| {
            grid.positions()
                .filter(|&pos| grid[pos] == Tile::Robot)
                .map(|pos| {
                    let distances = distances_from(grid, pos);
                    distances
                        .iter()
                        .find(|&(pos, _)| grid[*pos] == Tile::Shelter)
                        .map(|(_, &dist)| dist)
                        .unwrap()
                })
                .sum::<usize>()
        })
        .product();

    Some(result)
}

pub fn part_two(input: &str) -> Option<usize> {
    let result: usize = parse(input)
        .iter()
        .map(|grid| {
            let (starting_positions, target_distance_maps): (Vec<Pos>, Vec<HashMap<Pos, usize>>) =
                grid.positions()
                    .filter(|&pos| grid[pos] == Tile::Shelter)
                    .map(|pos| {
                        let distance_map = distances_from(grid, pos);
                        let robot = distance_map
                            .keys()
                            .find(|&&p| grid[p] == Tile::Robot)
                            .unwrap();
                        (*robot, distance_map)
                    })
                    .unzip();

            composite_shortest_distance_from(grid, starting_positions, &target_distance_maps)
                .unwrap()
        })
        .product();

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
