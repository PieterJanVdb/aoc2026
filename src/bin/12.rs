use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use advent_of_code::common::grid::{Dir, Grid, Pos};

advent_of_code::solution!(12, 1);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Wall,
    Path,
}

impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Wall),
            _ => Err(value),
        }
    }
}

#[derive(Debug)]
struct Room {
    mundane: Grid<Tile>,
    recursive: Grid<u8>,
}

type RoomCosts = HashMap<(Dir, Dir), usize>;

fn parse_room(input: &str) -> Option<(u8, Room)> {
    let mut split = input.split("\n\n");

    let header = split.next()?;
    let recursive = split.next()?;
    let mundane = split.next()?;

    let id = *header
        .strip_prefix("Room \"")?
        .strip_suffix("\":")?
        .as_bytes()
        .first()?;

    let recursive = recursive.parse().expect("valid recursive grid");
    let mundane = mundane.parse().expect("valid mundane grid");

    Some((id, Room { recursive, mundane }))
}

fn parse(input: &str) -> Option<HashMap<u8, Room>> {
    input.split("\n\n\n").map(parse_room).collect()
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
            if grid[neighbour] == Tile::Wall {
                continue;
            }

            queue.push_back((dist + 1, neighbour));
        }
    }

    distances
}

fn doors(height: usize, width: usize) -> [(Dir, Pos); 4] {
    let (mid_row, mid_col) = (height / 2, width / 2);
    [
        (Dir::Up, Pos::new(0, mid_col)),
        (Dir::Right, Pos::new(mid_row, width - 1)),
        (Dir::Down, Pos::new(height - 1, mid_col)),
        (Dir::Left, Pos::new(mid_row, 0)),
    ]
}

fn room_costs(grid: &Grid<Tile>) -> RoomCosts {
    let doors = doors(grid.height, grid.width);

    let mut costs = RoomCosts::new();
    for &(origin, start) in &doors {
        let dists = distances_from(grid, start);

        for &(dest, end) in &doors {
            if dest != origin
                && let Some(&dist) = dists.get(&end)
            {
                costs.insert((origin, dest), dist);
            }
        }
    }

    costs
}

fn level_up(grid: &Grid<u8>, prev: &HashMap<u8, RoomCosts>) -> RoomCosts {
    let outer = doors(grid.height, grid.width);
    let mut costs = RoomCosts::new();

    for &(origin, start) in &outer {
        let mut dist: HashMap<(Pos, Dir), usize> = HashMap::new();
        let mut heap = BinaryHeap::from([Reverse((0, start, origin))]);

        while let Some(Reverse((d, pos, at))) = heap.pop() {
            if dist.contains_key(&(pos, at)) {
                continue;
            }
            dist.insert((pos, at), d);

            // Cross a sub-room
            for (&(from, to), &cost) in &prev[&grid[pos]] {
                if from == at {
                    heap.push(Reverse((d + cost, pos, to)));
                }
            }

            // Step from edge of sub-room to near edge of another
            if let Some(next) = grid.step(pos, at) {
                heap.push(Reverse((d + 1, next, at.opposite())));
            }
        }

        for &(dest, end) in &outer {
            if dest != origin
                && let Some(&d) = dist.get(&(end, dest))
            {
                costs.insert((origin, dest), d);
            }
        }
    }

    costs
}

pub fn part_one(input: &str) -> Option<u64> {
    let rooms = parse(input)?;

    let room_costs_by_id: HashMap<u8, RoomCosts> = rooms
        .iter()
        .map(|(&id, room)| (id, room_costs(&room.mundane)))
        .collect();

    let mut costs = room_costs_by_id;
    for _ in 0..9 {
        costs = rooms
            .iter()
            .map(|(&id, room)| (id, level_up(&room.recursive, &costs)))
            .collect();
    }

    costs[&b'T']
        .get(&(Dir::Left, Dir::Right))
        .map(|&d| d as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
