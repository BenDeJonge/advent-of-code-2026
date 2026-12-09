//! In day 09, we get a rectangular grid of traces which must be connected to any another.
//!
//! In part 1, we make no assumptions and leave traces unconnected if needed.
//! We can solve this quickly by iterating over all currently unsolved traces
//! and checking the options that their neighbors still support.
//!
//! In part 2, we assume that the full grid must contain a single connected line of traces.

use std::{collections::BTreeSet, fs};

use strum::{EnumIter, IntoEnumIterator};

use crate::{
    Direction::{East, North, South, West},
    GridSpace::{Damaged, Obstructed, WithTrace},
};

const DATA_DAY_09: &str = "data/day09.txt";
const PRINT_FACTOR_ROW: usize = 1;
const PRINT_FACTOR_COL: usize = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, Ord, PartialOrd)]
enum Trace {
    NorthSouth,
    EastWest,
    SouthEast,
    SouthWest,
    NorthEast,
    NorthWest,
}

impl Trace {
    pub fn base_print_time(&self) -> usize {
        match self {
            Self::NorthSouth => 2,
            Self::EastWest => 3,
            Self::SouthEast => 5,
            Self::SouthWest => 7,
            Self::NorthEast => 11,
            Self::NorthWest => 13,
        }
    }

    pub fn total_print_time(&self, row: usize, col: usize) -> usize {
        (PRINT_FACTOR_ROW * row + PRINT_FACTOR_COL * col + 1) * self.base_print_time()
    }

    /// Direction signifies the outgoing direction.
    pub fn connects(&self, direction: &Direction) -> bool {
        self.connections().contains(direction)
    }

    pub fn connections(&self) -> [Direction; 2] {
        match self {
            Self::NorthSouth => [North, South],
            Self::EastWest => [East, West],
            Self::SouthEast => [South, East],
            Self::SouthWest => [South, West],
            Self::NorthEast => [North, East],
            Self::NorthWest => [North, West],
        }
    }
}

#[derive(Debug)]
struct InvalidTraceChar(char);

impl std::fmt::Display for InvalidTraceChar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid trace character {}", self.0)
    }
}

impl std::error::Error for InvalidTraceChar {}

impl TryFrom<char> for Trace {
    type Error = InvalidTraceChar;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '|' => Ok(Self::NorthSouth),
            '-' => Ok(Self::EastWest),
            'F' => Ok(Self::SouthEast),
            '7' => Ok(Self::SouthWest),
            'L' => Ok(Self::NorthEast),
            'J' => Ok(Self::NorthWest),
            other => Err(InvalidTraceChar(other)),
        }
    }
}

#[derive(Debug, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn inverse(&self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum GridSpace {
    Obstructed,
    WithTrace(Trace),
    Damaged(BTreeSet<Trace>),
}

fn get_all_trace_options() -> BTreeSet<Trace> {
    BTreeSet::from_iter(Trace::iter())
}

impl GridSpace {
    pub fn total_print_time(&self, row: usize, col: usize) -> usize {
        match self {
            Obstructed | Damaged(_) => 0,
            WithTrace(trace) => trace.total_print_time(row, col),
        }
    }
}

#[derive(Debug)]
struct InvalidGridSpaceChar(char);

impl std::fmt::Display for InvalidGridSpaceChar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid grid character {}", self.0)
    }
}

impl std::error::Error for InvalidGridSpaceChar {}

impl From<InvalidTraceChar> for InvalidGridSpaceChar {
    fn from(value: InvalidTraceChar) -> Self {
        Self(value.0)
    }
}

impl TryFrom<char> for GridSpace {
    type Error = InvalidGridSpaceChar;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstructed),
            '.' => Ok(Self::Damaged(get_all_trace_options())),
            other => Ok(Self::WithTrace(Trace::try_from(other)?)),
        }
    }
}

fn read_input(input: &str) -> Result<Vec<Vec<GridSpace>>, InvalidGridSpaceChar> {
    let mut grid: Vec<Vec<GridSpace>> = vec![];
    for line in input.lines() {
        grid.push(
            line.chars()
                .map(GridSpace::try_from)
                .collect::<Result<Vec<GridSpace>, InvalidGridSpaceChar>>()?,
        );
    }
    Ok(grid)
}

/// Filter all current trace candidates to those that can be connected to their neighbors.
fn get_possible_traces(
    options: &BTreeSet<Trace>,
    row: usize,
    col: usize,
    grid: &[Vec<GridSpace>],
) -> Vec<Trace> {
    options
        .iter()
        .filter(|option| is_compatible_with_neighbors(option, row, col, grid))
        .copied()
        .collect()
}

fn is_compatible_with_neighbors(
    candidate: &Trace,
    row: usize,
    col: usize,
    grid: &[Vec<GridSpace>],
) -> bool {
    [
        (North, row.checked_sub(1), Some(col)),
        (East, Some(row), col.checked_add(1)),
        (South, row.checked_add(1), Some(col)),
        (West, Some(row), col.checked_sub(1)),
    ]
    .iter()
    .all(|(direction, r, c)| {
        let neighbor = r
            .zip(*c)
            .and_then(|(r, c)| grid.get(r).and_then(|grid_row| grid_row.get(c)));
        is_compatible_with_neighbor(candidate, direction, neighbor)
    })
}

fn is_compatible_with_neighbor(
    candidate: &Trace,
    direction: &Direction,
    neighbor: Option<&GridSpace>,
) -> bool {
    let connects = candidate.connects(direction);
    let inverse = direction.inverse();

    match neighbor {
        // Allow traces that do not connect to a blockade.
        None | Some(Obstructed) => !connects,
        // Allow traces that connect to their neighboring trace.
        Some(WithTrace(trace)) => connects == trace.connects(&inverse),
        //
        Some(Damaged(options)) => options
            .iter()
            .any(|trace| connects == trace.connects(&inverse)),
    }
}

fn calculate_print_cost(grid: &[Vec<GridSpace>]) -> usize {
    grid.iter()
        .enumerate()
        .map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(|(c, space)| space.total_print_time(r, c))
                .sum::<usize>()
        })
        .sum()
}

/// Find all traces that can be connected to their neighbors.
fn part_1(grid: &mut [Vec<GridSpace>]) -> usize {
    let mut improved = true;
    let rows = grid.len();
    let cols = grid[0].len();
    while improved {
        improved = false;

        for row in 0..rows {
            for col in 0..cols {
                match &grid[row][col] {
                    Obstructed | WithTrace(_) => continue,

                    Damaged(options) => {
                        let reviewed: Vec<Trace> = get_possible_traces(options, row, col, grid);
                        if reviewed.is_empty() {
                            panic!("cannot place any trace at ({row}, {col})")
                        }
                        if reviewed.len() < options.len() {
                            improved = true;
                        }
                        if reviewed.len() == 1 {
                            grid[row][col] = WithTrace(reviewed[0]);
                        } else {
                            grid[row][col] = Damaged(BTreeSet::from_iter(reviewed));
                        }
                    }
                }
            }
        }
    }

    calculate_print_cost(grid)
}

fn part_2(grid: &mut [Vec<GridSpace>]) -> usize {
    todo!("actually update the grid");
    // calculate_print_cost(grid)
}

fn main() {
    let input = fs::read_to_string(DATA_DAY_09).expect("cannot read");
    let mut grid = read_input(&input).expect("cannot parse");
    let sol_1 = part_1(&mut grid);
    println!("part 1 {}", sol_1);
    let sol_2 = part_2(&mut grid);
    println!("part 2 {}", sol_2);
}

#[cfg(test)]
mod test {
    use pretty_assertions::assert_eq;
    use std::{collections::BTreeSet, fs, sync::LazyLock};

    use crate::{
        DATA_DAY_09,
        GridSpace::{self, Damaged, Obstructed, WithTrace},
        Trace::{EastWest, NorthEast, NorthSouth, NorthWest, SouthEast, SouthWest},
        calculate_print_cost, get_all_trace_options, get_possible_traces, part_1, part_2,
        read_input,
    };

    const INPUT_SMALL: &str = "...#..
......
F...F.
L..7..
......
...#..
";

    static INPUT_GRID: LazyLock<Vec<Vec<GridSpace>>> = LazyLock::new(|| {
        vec![
            vec![
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Obstructed,
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
            ],
            vec![
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
            ],
            vec![
                WithTrace(SouthEast),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                WithTrace(SouthEast),
                Damaged(get_all_trace_options()),
            ],
            vec![
                WithTrace(NorthEast),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                WithTrace(SouthWest),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
            ],
            vec![
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
            ],
            vec![
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
                Obstructed,
                Damaged(get_all_trace_options()),
                Damaged(get_all_trace_options()),
            ],
        ]
    });

    #[test]
    fn test_get_all_trace_options() {
        assert_eq!(
            get_all_trace_options(),
            BTreeSet::from_iter([
                NorthEast, NorthSouth, NorthWest, SouthEast, SouthWest, EastWest
            ])
        );
    }

    #[test]
    fn test_read_input() {
        let read = read_input(INPUT_SMALL).expect("cannot parse");
        assert_eq!(read, *INPUT_GRID)
    }

    #[test]
    fn test_get_possible_traces_p_0_0() {
        assert_eq!(
            get_possible_traces(&get_all_trace_options(), 0, 0, &INPUT_GRID),
            vec![SouthEast],
            "(0, 0): SE"
        );
    }

    #[test]
    fn test_get_possible_traces_p_0_1() {
        assert_eq!(
            get_possible_traces(&get_all_trace_options(), 0, 1, &INPUT_GRID),
            vec![EastWest, SouthEast, SouthWest,],
            "(0, 1): SW, SE, EW"
        );
    }

    #[test]
    fn test_get_possible_traces_p_1_1() {
        assert_eq!(
            get_possible_traces(&get_all_trace_options(), 1, 1, &INPUT_GRID),
            vec![
                NorthSouth, EastWest, SouthEast, SouthWest, NorthEast, NorthWest
            ],
            "(1, 1): NS, EW, SW, NE, NW"
        );
    }

    #[test]
    fn test_get_possible_traces_p_1_4() {
        assert_eq!(
            get_possible_traces(&get_all_trace_options(), 1, 4, &INPUT_GRID),
            vec![EastWest, NorthEast, NorthWest],
            "(1, 1): EW, NE, NW"
        );
    }

    #[test]
    fn test_calculate_print_cost() {
        let input = "F-7
|#|
L-J";
        let grid = read_input(input).expect("cannot read");
        assert_eq!(calculate_print_cost(&grid), 50_104)
    }

    #[test]
    fn test_part_1_small() {
        let mut grid = INPUT_GRID.clone();
        assert_eq!(part_1(&mut grid), 290_521)
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(DATA_DAY_09).expect("cannot read");
        let mut grid = read_input(&input).expect("cannot parse");
        assert_eq!(part_1(&mut grid), 7_962_637_561)
    }

    #[test]
    fn test_part_2_small() {
        let mut grid = INPUT_GRID.clone();
        assert_eq!(part_2(&mut grid), 662_985);
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(DATA_DAY_09).expect("cannot read");
        let mut grid = read_input(&input).expect("cannot parse");
        part_1(&mut grid);
        assert_eq!(part_2(&mut grid), 1);
    }
}
