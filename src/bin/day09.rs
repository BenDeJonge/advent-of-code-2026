//! In day 09, we get a rectangular grid of traces which must be connected to any another.
//!
//! In part 1, we make no assumptions and leave traces unconnected if needed.
//! We can solve this quickly by iterating over all currently unsolved traces
//! and checking the options that their neighbors still support.
//!
//! In part 2, we assume that the full grid must contain a single connected line
//! of traces. In essence, we must construct a Hamiltonian cycle. No algorithm
//! with nicely behaved polynomial complexity is known to exist. However, some
//! ground rules are known for it to be possible that any graph contains such a
//! cycle:
//! 1. The graph must have exactly one connected component i.e., be connected.
//!    Indeed, if a graph is disjoint, all vertices cannot be connected.
//! 2. The graph must not have a cut vertex that, once removed, splits the graph
//!    in multiple connected components. Below, vertex `c` is a cut vertex.
//!
//!     ```text
//!     a       e         a       e  
//!     | \   /  \        |        \
//!     |   c     g --->  |        g
//!     | / | \  /        |        /
//!     c   d   f         c   d   f  
//!     ```
//! Especially the requirement of connectedness is useful here, as it can be
//! evaluated in O(N), with N the number of vertices. Since this is a cheap
//! check, compared to the exponentially growing DFS complexity, it can be run
//! after each placed node to ensure that any cycle is still feasible.

use std::{collections::VecDeque, fmt::Debug, fs};

use strum::{EnumIter, FromRepr, IntoEnumIterator};

use crate::{
    Direction::{East, North, South, West},
    GridSpace::{Damaged, Obstructed, WithTrace},
    Trace::{EastWest, NorthEast, NorthSouth, NorthWest, SouthEast, SouthWest},
    TraceFromDirectionSetError::{SetContainsMultiple, SetIsEmpty},
};

const DATA_DAY_09: &str = "data/day09.txt";
const PRINT_FACTOR_ROW: usize = 1;
const PRINT_FACTOR_COL: usize = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, EnumIter, FromRepr)]
#[repr(u8)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    const fn bit(self) -> u8 {
        1 << self as u8
    }

    const fn inverse(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    pub fn offset(&self, coord: [usize; 2]) -> Option<[usize; 2]> {
        let [row, col] = coord;
        Some(match self {
            Self::North => [row.checked_sub(1)?, col],
            Self::East => [row, col.checked_add(1)?],
            Self::South => [row.checked_add(1)?, col],
            Self::West => [row, col.checked_sub(1)?],
        })
    }
}

/// A struct that encodes the available outgoing cardinal directions of a cell as a bitmask.
#[derive(Clone, Copy, Eq, PartialEq)]
struct DirectionSet(u8);

impl DirectionSet {
    /// All 4 cardinal directions are possible.
    const ALL: Self = Self(0b0000_1111);
    /// No cardinal direction is possible.
    const EMPTY: Self = Self(0b0000_0000);

    /// Create a new [DirectionSet] from the 4 valid final bits of a [u8].
    ///
    /// ```
    /// # use crate::DirectionSet;
    /// let set = DirectionSet::new(0b1111_0011);
    /// assert_eq!(set, DirectionSet(0b0000_0011));
    /// ```
    pub const fn new(value: u8) -> Self {
        Self(value & Self::ALL.0)
    }

    pub const fn len(&self) -> usize {
        self.0.count_ones() as usize
    }

    pub const fn is_empty(&self) -> bool {
        self.0 == Self::EMPTY.0
    }

    pub const fn is_single_trace(&self) -> bool {
        self.len() == 2
    }

    const fn binary_and(&self, rhs: &Self) -> Self {
        Self::new(self.0 & rhs.0)
    }

    const fn binary_or(&self, rhs: &Self) -> Self {
        Self::new(self.0 | rhs.0)
    }

    const fn binary_not(&self) -> Self {
        Self::new(!self.0)
    }

    pub const fn contains_direction(&self, direction: &Direction) -> bool {
        (self.0 & direction.bit()) != 0
    }

    pub const fn contains_trace(&self, trace: &Trace) -> bool {
        self.binary_and(&trace.directions()).is_single_trace()
    }

    pub fn possible_traces(&self) -> impl Iterator<Item = Trace> {
        Trace::iter().filter(|trace| self.contains_trace(trace))
    }
}

impl Debug for DirectionSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:#04b}", self.0)
    }
}

struct DirectionSetIter {
    i: u8,
    set: DirectionSet,
}

impl Iterator for DirectionSetIter {
    type Item = Direction;
    fn next(&mut self) -> Option<Self::Item> {
        while (usize::from(self.i) < Direction::iter().len()) & (((1 << self.i) & self.set.0) == 0)
        {
            self.i += 1;
        }
        let value = Direction::from_repr(self.i);
        self.i += 1;
        value
    }
}

impl IntoIterator for DirectionSet {
    type Item = Direction;
    type IntoIter = DirectionSetIter;
    fn into_iter(self) -> Self::IntoIter {
        DirectionSetIter { i: 0, set: self }
    }
}

impl From<Direction> for DirectionSet {
    fn from(value: Direction) -> Self {
        DirectionSet(value.bit())
    }
}

#[derive(Debug)]
enum DirectionFromDirectionSetError {
    SetIsEmpty,
    SetContainsMultiple,
}

impl std::fmt::Display for DirectionFromDirectionSetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SetIsEmpty => write!(f, "set contains no traces"),
            Self::SetContainsMultiple => write!(f, "set contains multiple traces"),
        }
    }
}

impl std::error::Error for DirectionFromDirectionSetError {}
impl TryFrom<DirectionSet> for Direction {
    type Error = DirectionFromDirectionSetError;
    fn try_from(value: DirectionSet) -> Result<Self, Self::Error> {
        match value.len() {
            0 => Err(Self::Error::SetIsEmpty),
            1 => Ok(value.into_iter().next().unwrap()),
            _ => Err(Self::Error::SetContainsMultiple),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Ord, PartialOrd, EnumIter, FromRepr)]
#[repr(u8)]
enum Trace {
    NorthSouth,
    EastWest,
    SouthEast,
    SouthWest,
    NorthEast,
    NorthWest,
}

impl Trace {
    pub const fn base_print_time(&self) -> usize {
        match self {
            Self::NorthSouth => 2,
            Self::EastWest => 3,
            Self::SouthEast => 5,
            Self::SouthWest => 7,
            Self::NorthEast => 11,
            Self::NorthWest => 13,
        }
    }

    pub const fn total_print_time(&self, row: usize, col: usize) -> usize {
        (PRINT_FACTOR_ROW * row + PRINT_FACTOR_COL * col + 1) * self.base_print_time()
    }

    const fn directions(self) -> DirectionSet {
        DirectionSet(match self {
            NorthSouth => North.bit() | South.bit(),
            EastWest => East.bit() | West.bit(),
            SouthEast => South.bit() | East.bit(),
            SouthWest => South.bit() | West.bit(),
            NorthEast => North.bit() | East.bit(),
            NorthWest => North.bit() | West.bit(),
        })
    }
}

#[derive(Debug)]
enum TraceFromDirectionSetError {
    SetIsEmpty,
    SetContainsMultiple,
}

impl std::fmt::Display for TraceFromDirectionSetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SetIsEmpty => write!(f, "set contains no traces"),
            Self::SetContainsMultiple => write!(f, "set contains multiple traces"),
        }
    }
}

impl std::error::Error for TraceFromDirectionSetError {}

impl TryFrom<DirectionSet> for Trace {
    type Error = TraceFromDirectionSetError;
    fn try_from(value: DirectionSet) -> Result<Self, Self::Error> {
        Trace::iter()
            .find(|trace| trace.directions() == value)
            .ok_or(if value.is_empty() {
                SetIsEmpty
            } else {
                SetContainsMultiple
            })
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

#[derive(Debug, Clone, PartialEq, Eq)]
enum GridSpace {
    Obstructed,
    WithTrace(Trace),
    Damaged(DirectionSet),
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
            '.' => Ok(Self::Damaged(DirectionSet::ALL)),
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

fn find_damaged(grid: &[Vec<GridSpace>]) -> VecDeque<[usize; 2]> {
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(c, space)| match space {
                    Damaged(_) => Some([r, c]),
                    _ => None,
                })
        })
        .collect::<VecDeque<[usize; 2]>>()
}

fn damaged_neighbors(grid: &[Vec<GridSpace>], coord: [usize; 2]) -> VecDeque<[usize; 2]> {
    Direction::iter()
        .filter_map(|d| d.offset(coord))
        .filter(|&[r, c]| matches!(grid.get(r).and_then(|g| g.get(c)), Some(Damaged(_))))
        .collect()
}

/// Iteratively tighten the options of the [Damaged] traces.
/// Returns ``true`` when valid grid was found and ``false`` otherwise.
fn improve_grid(grid: &mut [Vec<GridSpace>], damaged: &mut VecDeque<[usize; 2]>) -> bool {
    while let Some([row, col]) = damaged.pop_front() {
        // In case a cell is double-queued.
        let Damaged(candidate) = grid[row][col] else {
            continue;
        };

        let improved = improve_cell(candidate, [row, col], grid);
        // No improvement.
        if improved == candidate {
            continue;
        }
        match improved.len() {
            // We can no longer connect 2 directions.
            0 | 1 => {
                return false;
            }
            // A trace has been found.
            2 => {
                grid[row][col] = WithTrace(Trace::try_from(improved).unwrap());
            }
            // The options have been limited.
            _ => {
                grid[row][col] = GridSpace::Damaged(improved);
            }
        }

        // Once a cell has been improved, its neighbors become good next candidates.
        damaged.extend(damaged_neighbors(grid, [row, col]));
    }
    true
}

fn improve_cell(
    candidate: DirectionSet,
    coord: [usize; 2],
    grid: &[Vec<GridSpace>],
) -> DirectionSet {
    let mut required = DirectionSet::EMPTY;
    let mut forbidden = DirectionSet::EMPTY;

    for direction in Direction::iter() {
        let direction_set = DirectionSet::from(direction);
        let neighbor = direction
            .offset(coord)
            .and_then(|[r, c]| grid.get(r)?.get(c));

        match neighbor {
            // Forbidden to connect to out of bounds or obstructed cell.
            None | Some(Obstructed) => {
                forbidden = forbidden.binary_or(&direction_set);
            }
            Some(WithTrace(trace)) => {
                // Required to connect to available neighbor.
                if trace.directions().contains_direction(&direction.inverse()) {
                    required = required.binary_or(&direction_set);
                }
                // Forbidden to connect to unavailable neighbor.
                else {
                    forbidden = forbidden.binary_or(&direction_set);
                }
            }
            Some(Damaged(set)) => {
                // Forbidden to connect to unavailable neighbor.
                if !set.contains_direction(&direction.inverse()) {
                    forbidden = forbidden.binary_or(&direction_set);
                }
            }
        }
    }

    let possible = candidate.binary_and(&forbidden.binary_not());
    // This is a contradiction, at most 2 directions can be required.
    if required.len() > 2 {
        return DirectionSet::EMPTY;
    }
    // A required direction is no longer possible.
    if !required.binary_and(&possible.binary_not()).is_empty() {
        return DirectionSet::EMPTY;
    }
    // Have all edges been fully constrained?
    if required.is_single_trace() {
        required
    } else {
        possible
    }
}

/// Find all traces that can be connected to their neighbors.
fn part_1(grid: &mut [Vec<GridSpace>]) -> usize {
    let mut damaged = find_damaged(grid);
    improve_grid(grid, &mut damaged);
    calculate_print_cost(grid)
}

/// Get the first [WithTrace] space and an incoming direction.
fn find_start(grid: &[Vec<GridSpace>]) -> Option<([usize; 2], Direction)> {
    for (r, row) in grid.iter().enumerate() {
        for (c, space) in row.iter().enumerate() {
            if let WithTrace(trace) = space {
                let start = [r, c];
                let incoming = trace.directions().into_iter().next().unwrap();
                return Some((start, incoming));
            }
        }
    }
    None
}

/// A small enum to select the next step in [walk_graph] function's DFS.
enum Step {
    /// A fixed point ([WithTrace]), which can be followed without search.
    Fixed {
        coord: [usize; 2],
        incoming: Direction,
    },
    /// A currently undecided point ([Damaged]), which must be explored in DFS.
    Undecided {
        coord: [usize; 2],
        incoming: Direction,
    },
    /// An illegal position ([Obstructed] or out of bounds).
    /// This should not happen for valid inputs.
    Illegal,
}

/// Follow the ``incoming`` direction at ``coord`` to a new position and incoming direction.
fn step_along_graph(coord: [usize; 2], incoming: Direction, grid: &[Vec<GridSpace>]) -> Step {
    let [row, col] = coord;
    match grid.get(row).and_then(|g| g.get(col)) {
        None | Some(Obstructed) => Step::Illegal,
        Some(WithTrace(trace)) => {
            let incoming_set = DirectionSet::from(incoming);
            let outgoing_set = trace.directions().binary_and(&incoming_set.binary_not());
            let Ok(outgoing) = Direction::try_from(outgoing_set) else {
                return Step::Illegal;
            };
            match outgoing.offset(coord) {
                Some(dst) => Step::Fixed {
                    coord: dst,
                    incoming: outgoing.inverse(),
                },
                None => Step::Illegal,
            }
        }
        Some(Damaged(_)) => Step::Undecided { coord, incoming },
    }
}

/// We are looking for a Hamiltonian cycle. This can only exist if the number of
/// connected components in the graph is exactly once.
fn is_connected_graph(grid: &[Vec<GridSpace>], len: usize) -> bool {
    // A direction set for each possible gridspace.
    let allowed = |r: usize, c: usize| match &grid[r][c] {
        Damaged(set) => *set,
        WithTrace(trace) => trace.directions(),
        Obstructed => DirectionSet::EMPTY,
    };

    let (rows, cols) = (grid.len(), grid[0].len());
    let ([start_row, start_col], _) = find_start(grid).unwrap();

    let mut seen = vec![vec![false; cols]; rows];
    let mut stack = vec![[start_row, start_col]];
    seen[start_row][start_col] = true;
    let mut count = 1;

    // Run a DFS over all still available directions from the current position.
    // If the graph is still connected, every node can still be visited.
    // This runs in O(N), which is comparatively cheap.
    while let Some([r, c]) = stack.pop() {
        for d in allowed(r, c) {
            if let Some([r, c]) = d.offset([r, c])
                // Is in bounds
                && r < rows
                && c < cols
                // Not explored before
                && !seen[r][c]
                // The node is connected to its neighbor.
                && allowed(r, c).contains_direction(&d.inverse())
            {
                seen[r][c] = true;
                count += 1;
                stack.push([r, c]);
            }
        }
    }
    count == len
}

/// A simple struct to follow up on the current state of the DFS graph walk.
#[derive(PartialEq, Clone, Copy)]
struct WalkState {
    coord: [usize; 2],
    incoming: Direction,
    len: usize,
}

/// Recursively walk the graph one node at a time in DFS-fashion.
/// Early returns when exploring undecided options are available when:
/// - filling in now-forced spaces leads to an illegal graph
/// - the graph can no longer be connected.
fn walk_graph(
    grid: &[Vec<GridSpace>],
    destination: WalkState,
    mut current: WalkState,
) -> Option<Vec<Vec<GridSpace>>> {
    loop {
        if current.len > 0 && current.coord == destination.coord {
            if destination == current {
                return Some(grid.to_vec());
            } else {
                return None;
            }
        }
        match step_along_graph(current.coord, current.incoming, grid) {
            Step::Illegal => return None,
            Step::Fixed { coord, incoming } => {
                current.coord = coord;
                current.incoming = incoming;
                current.len += 1;
            }
            Step::Undecided {
                coord: [r, c],
                incoming: neighbor_in,
            } => {
                let Damaged(set) = grid[r][c] else {
                    unreachable!("only damaged tiles are explored")
                };
                // Loop over all possible traces an undecided position could be.
                for trace in set
                    .possible_traces()
                    .filter(|trace| trace.directions().contains_direction(&neighbor_in))
                {
                    let mut backup = grid.to_vec();
                    backup[r][c] = WithTrace(trace);
                    let mut queue = damaged_neighbors(&backup, [r, c]);
                    // An invalid graph is constructed when placing now-forced edges.
                    if !improve_grid(&mut backup, &mut queue) {
                        continue;
                    }
                    // The graph is no longer connected and thus has no Hamiltonian cycle.
                    if !is_connected_graph(&backup, destination.len) {
                        continue;
                    }
                    // The graph is still fine so we explore deeper in DFS.
                    if let Some(solved) = walk_graph(&backup, destination, current) {
                        return Some(solved);
                    }
                }
                // Every possible trace at this vertex failed so backtrack.
                return None;
            }
        }
    }
}

/// Find a single connected path through all non-[Obstructed] spaces that fills in all [Damaged] ones.
fn part_2(grid: &mut [Vec<GridSpace>]) -> Option<usize> {
    let (coord, incoming) = find_start(grid)?;
    let len = grid
        .iter()
        .flatten()
        .filter(|space| !matches!(space, Obstructed))
        .count();

    let destination = WalkState {
        coord,
        incoming,
        len,
    };
    let current = WalkState {
        coord,
        incoming,
        len: 0,
    };
    let walked = walk_graph(grid, destination, current)?;

    Some(calculate_print_cost(&walked))
}

fn main() {
    let input = fs::read_to_string(DATA_DAY_09).expect("cannot read");
    let mut grid = read_input(&input).expect("cannot parse");
    println!("part 1 {}", part_1(&mut grid));
    println!("part 2 {}", part_2(&mut grid).unwrap());
}

#[cfg(test)]
mod test {
    use pretty_assertions::assert_eq;
    use std::{fs, sync::LazyLock};

    use crate::{
        DATA_DAY_09,
        Direction::{self, East, North, South, West},
        DirectionSet,
        GridSpace::{self, Damaged, Obstructed, WithTrace},
        Trace::{NorthEast, SouthEast, SouthWest},
        calculate_print_cost, improve_cell, part_1, part_2, read_input,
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
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Obstructed,
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
            ],
            vec![
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
            ],
            vec![
                WithTrace(SouthEast),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                WithTrace(SouthEast),
                Damaged(DirectionSet::ALL),
            ],
            vec![
                WithTrace(NorthEast),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                WithTrace(SouthWest),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
            ],
            vec![
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
            ],
            vec![
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
                Obstructed,
                Damaged(DirectionSet::ALL),
                Damaged(DirectionSet::ALL),
            ],
        ]
    });

    #[test]
    fn test_read_input() {
        let read = read_input(INPUT_SMALL).expect("cannot parse");
        assert_eq!(read, *INPUT_GRID)
    }

    #[test]
    fn test_direction_set_iter() {
        let set = DirectionSet::new(0b0000_1011);
        let directions: Vec<Direction> = set.into_iter().collect();
        let expected = vec![North, East, West];
        assert_eq!(directions, expected);
    }

    #[test]
    fn test_improve_cell_p_0_0() {
        assert_eq!(
            improve_cell(DirectionSet::ALL, [0, 0], &INPUT_GRID),
            DirectionSet(East.bit() | South.bit()),
            "(0, 0): ES"
        );
    }

    #[test]
    fn test_improve_cell_p_0_1() {
        assert_eq!(
            improve_cell(DirectionSet::ALL, [0, 1], &INPUT_GRID),
            DirectionSet(East.bit() | South.bit() | West.bit()),
            "(0, 1): ESW"
        );
    }

    #[test]
    fn test_improve_cell_p_1_1() {
        assert_eq!(
            improve_cell(DirectionSet::ALL, [1, 1], &INPUT_GRID),
            DirectionSet::ALL,
            "(1, 1): NESW"
        );
    }

    #[test]
    fn test_improve_cell_p_1_4() {
        assert_eq!(
            improve_cell(DirectionSet::ALL, [1, 4], &INPUT_GRID),
            DirectionSet(North.bit() | East.bit() | West.bit()),
            "(1, 1): NEW"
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
        part_1(&mut grid);
        assert_eq!(part_2(&mut grid).unwrap(), 662_985);
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(DATA_DAY_09).expect("cannot read");
        let mut grid = read_input(&input).expect("cannot parse");
        part_1(&mut grid);
        assert_eq!(part_2(&mut grid).unwrap(), 8_722_479_491);
    }
}
