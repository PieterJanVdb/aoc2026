advent_of_code::solution!(9);

use advent_of_code::common::grid::{Dir, Grid, Pos};
use itertools::Itertools;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Tile {
    const TRACES: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::DownRight,
        Tile::DownLeft,
        Tile::UpRight,
        Tile::UpLeft,
    ];

    fn exits(self) -> Option<[Dir; 2]> {
        use Dir::*;
        match self {
            Tile::Vertical => Some([Up, Down]),
            Tile::Horizontal => Some([Left, Right]),
            Tile::DownRight => Some([Down, Right]),
            Tile::DownLeft => Some([Down, Left]),
            Tile::UpRight => Some([Up, Right]),
            Tile::UpLeft => Some([Up, Left]),
            Tile::Obstruction | Tile::Damaged => None,
        }
    }

    fn connects(self, dir: Dir) -> bool {
        self.exits().is_some_and(|exits| exits.contains(&dir))
    }

    fn print_time(self) -> u64 {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
            Tile::Obstruction | Tile::Damaged => 0,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(c: char) -> Result<Self, char> {
        match c {
            '#' => Ok(Tile::Obstruction),
            '.' => Ok(Tile::Damaged),
            '|' => Ok(Tile::Vertical),
            '-' => Ok(Tile::Horizontal),
            'F' => Ok(Tile::DownRight),
            '7' => Ok(Tile::DownLeft),
            'L' => Ok(Tile::UpRight),
            'J' => Ok(Tile::UpLeft),
            other => Err(other),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let c = match self {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::DownRight => 'F',
            Tile::DownLeft => '7',
            Tile::UpRight => 'L',
            Tile::UpLeft => 'J',
        };
        write!(f, "{c}")
    }
}

fn fits(grid: &Grid<Tile>, pos: Pos, shape: Tile) -> bool {
    Dir::ALL.into_iter().all(|dir| {
        let neighbour = grid.step(pos, dir).map_or(Tile::Obstruction, |n| grid[n]);
        neighbour == Tile::Damaged || shape.connects(dir) == neighbour.connects(dir.opposite())
    })
}

enum Path {
    Open,
    Closed(usize),
}

fn follow(grid: &Grid<Tile>, start: Pos) -> Path {
    let mut dir = grid[start].exits().unwrap()[0];
    let mut pos = start;
    let mut len = 0;

    loop {
        pos = grid.step(pos, dir).unwrap();
        len += 1;

        if pos == start {
            return Path::Closed(len);
        }

        let Some([a, b]) = grid[pos].exits() else {
            return Path::Open;
        };

        dir = if a == dir.opposite() { b } else { a };
    }
}

fn place(grid: &mut Grid<Tile>, pos: Pos, tile: Tile, traces: usize) -> bool {
    grid[pos] = tile;
    match follow(grid, pos) {
        Path::Open => true,
        Path::Closed(len) => len == traces,
    }
}

fn trace_count(grid: &Grid<Tile>) -> usize {
    grid.positions()
        .filter(|&p| grid[p] != Tile::Obstruction)
        .count()
}

fn repair(mut grid: Grid<Tile>, traces: usize) -> Option<Grid<Tile>> {
    let mut todo: Vec<Pos> = grid
        .positions()
        .filter(|&p| grid[p] == Tile::Damaged)
        .collect();

    while let Some(pos) = todo.pop() {
        if grid[pos] != Tile::Damaged {
            continue;
        }

        let Ok(shape) = Tile::TRACES
            .into_iter()
            .filter(|&shape| fits(&grid, pos, shape))
            .exactly_one()
        else {
            continue;
        };

        if !place(&mut grid, pos, shape, traces) {
            return None;
        }
        todo.extend(grid.neighbours(pos).filter(|&n| grid[n] == Tile::Damaged));
    }

    Some(grid)
}

fn deduce(grid: Grid<Tile>, traces: usize) -> Option<Grid<Tile>> {
    let grid = repair(grid, traces)?;

    let Some(pos) = grid.positions().find(|&p| grid[p] == Tile::Damaged) else {
        return Some(grid);
    };

    Tile::TRACES
        .into_iter()
        .filter(|&tile| fits(&grid, pos, tile))
        .find_map(|tile| {
            let mut attempt = grid.clone();
            if !place(&mut attempt, pos, tile, traces) {
                return None;
            }
            deduce(attempt, traces)
        })
}

fn cost(grid: &Grid<Tile>) -> u64 {
    grid.positions()
        .map(|p| grid[p].print_time() * (1 + p.row + 1000 * p.col) as u64)
        .sum()
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid: Grid<Tile> = input.parse().ok()?;
    let traces = trace_count(&grid);
    repair(grid, traces).map(|grid| cost(&grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid: Grid<Tile> = input.parse().ok()?;
    let traces = trace_count(&grid);
    deduce(grid, traces).map(|grid| cost(&grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
