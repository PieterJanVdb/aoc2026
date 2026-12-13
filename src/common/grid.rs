use std::fmt;
use std::ops::{Index, IndexMut};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pos {
    pub row: usize,
    pub col: usize,
}

impl Pos {
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Right => Dir::Left,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Grid<T> {
    pub cells: Vec<T>,
    pub width: usize,
    pub height: usize,
}

impl<T> Grid<T> {
    pub fn contains(&self, pos: Pos) -> bool {
        pos.row < self.height && pos.col < self.width
    }

    fn offset(&self, pos: Pos) -> Option<usize> {
        self.contains(pos).then(|| pos.row * self.width + pos.col)
    }

    pub fn get(&self, pos: Pos) -> Option<&T> {
        self.offset(pos).map(|i| &self.cells[i])
    }

    pub fn step(&self, pos: Pos, dir: Dir) -> Option<Pos> {
        let next = match dir {
            Dir::Up => Pos {
                row: pos.row.checked_sub(1)?,
                ..pos
            },
            Dir::Down => Pos {
                row: pos.row + 1,
                ..pos
            },
            Dir::Left => Pos {
                col: pos.col.checked_sub(1)?,
                ..pos
            },
            Dir::Right => Pos {
                col: pos.col + 1,
                ..pos
            },
        };
        self.contains(next).then_some(next)
    }

    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        let width = self.width;
        (0..self.cells.len()).map(move |i| Pos {
            row: i / width,
            col: i % width,
        })
    }

    pub fn neighbours(&self, pos: Pos) -> impl Iterator<Item = Pos> {
        Dir::ALL
            .into_iter()
            .filter_map(move |dir| self.step(pos, dir))
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;

    fn index(&self, pos: Pos) -> &T {
        self.get(pos).expect("position out of bounds")
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    fn index_mut(&mut self, pos: Pos) -> &mut T {
        let i = self.offset(pos).expect("position out of bounds");
        &mut self.cells[i]
    }
}

#[derive(Debug)]
pub enum ParseGridError<E> {
    Empty,
    RaggedRow { row: usize },
    InvalidCell(E),
}

impl<T: TryFrom<char>> FromStr for Grid<T> {
    type Err = ParseGridError<T::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.lines().next().map_or(0, |line| line.chars().count());
        if width == 0 {
            return Err(ParseGridError::Empty);
        }

        let mut cells = Vec::with_capacity(s.len());
        for (row, line) in s.lines().enumerate() {
            let before = cells.len();
            for c in line.chars() {
                cells.push(T::try_from(c).map_err(ParseGridError::InvalidCell)?);
            }
            if cells.len() - before != width {
                return Err(ParseGridError::RaggedRow { row });
            }
        }

        let height = cells.len() / width;
        Ok(Grid {
            cells,
            width,
            height,
        })
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in self.cells.chunks(self.width) {
            for cell in row {
                write!(f, "{cell}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
