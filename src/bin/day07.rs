//! In day 07, we get a list of coordinates in function of other coordinates.
//!
//! For part 1, we track all fully determined coordinates and recursively
//! traverse the graph of connected coordinates.
//!
//! For part 2, we need to find the coordinate of a node which is only defined
//! once as an argument for another clue, which cannot be solved with the
//! previous approach. Instead, we need to realize that we got a system of
//! linear equations, for which holds:
//!
//! - offset
//! ```text
//! x1 = x2 + A -->   x1  x2  x3
//!                 [  1  -1   0] [A]
//! ```
//!
//! - midpoint
//! ```text
//! x1 = x2/2 + x3/2 -->   x1  x2  x3
//!                      [ -1 1/2 1/2] [0]
//! ```
//!
//! - defined
//! ```text
//! x1 = B -->   x1  x2  x3
//!            [  1   0   0] [B]
//! ```
//!
//! which can be grouped as
//!
//! ```text
//! [  1  -1   0] [A]
//! [ -1 1/2 1/2] [0]
//! [  1   0   0] [B]
//! ```
//!
//! Even though many equations are not completely constrained, an optimal
//! solution can still be found with a least squares algorithm. Some additional
//! validation through singular value decomposition is then required to ensure
//! that no other solution could satisfy the given constraints.
//!
//! See src/day07.py.

use nom::{
    Finish, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, i32 as parse_i32, line_ending},
    combinator::map,
    multi::separated_list1,
    sequence::separated_pair,
};
use std::{
    collections::HashMap,
    fmt::Display,
    fs::{self},
    ops::Add,
};

use crate::State::{Defined, Midpoint, Offset};

const DATA_DAY_07: &str = "data/day07.txt";
const SHOVEL: &str = "SHOVEL";

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn midpoint(&self, other: &Point) -> Point {
        Self::new((self.x + other.x) / 2, (self.y + other.y) / 2)
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, rhs: Self) -> Self::Output {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum State<'a> {
    Defined(Point),
    Offset(Point, &'a str),
    Midpoint(&'a str, &'a str),
}

#[derive(Debug, PartialEq, Clone)]
struct Clue<'a> {
    name: &'a str,
    state: State<'a>,
}

impl<'a> Clue<'a> {
    pub fn new(name: &'a str, state: State<'a>) -> Self {
        Self { name, state }
    }
}

fn read_input<'a>(input: &'a str) -> Result<Vec<Clue<'a>>, nom::error::Error<&'a str>> {
    separated_list1(line_ending, parse_clue)
        .parse(input)
        .finish()
        .map(|(_, clues)| clues)
}

fn parse_point(input: &str) -> IResult<&str, Point> {
    map(separated_pair(parse_i32, char(','), parse_i32), |(x, y)| {
        Point::new(x, y)
    })
    .parse(input)
}

fn parse_clue(input: &str) -> IResult<&str, Clue<'_>> {
    alt([parse_defined, parse_offset, parse_midpoint]).parse(input)
}

fn parse_defined(input: &str) -> IResult<&str, Clue<'_>> {
    map(
        separated_pair(alpha1, tag(" is at "), parse_point),
        |(name, point)| Clue::new(name, Defined(point)),
    )
    .parse(input)
}

fn parse_offset(input: &str) -> IResult<&str, Clue<'_>> {
    map(
        (alpha1, tag(" is "), parse_point, tag(" from "), alpha1),
        |(name, _, point, _, src)| Clue::new(name, Offset(point, src)),
    )
    .parse(input)
}

fn parse_midpoint(input: &str) -> IResult<&str, Clue<'_>> {
    map(
        (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1),
        |(name, _, left, _, right)| Clue::new(name, Midpoint(left, right)),
    )
    .parse(input)
}

/// Recursively solve the graph of connected clues.
/// Returns `None` if a clue or one of its sources is missing.
fn solve<'a>(name: &'a str, clues: &mut HashMap<&'a str, Clue<'a>>) -> Option<Point> {
    let state = clues.get(name)?.state;
    let dst = match state {
        Defined(p) => return Some(p),
        Offset(dist, src_name) => solve(src_name, clues)? + dist,
        Midpoint(left_name, right_name) => {
            solve(left_name, clues)?.midpoint(&solve(right_name, clues)?)
        }
    };
    clues.get_mut(name)?.state = Defined(dst);
    Some(dst)
}

/// In part 1, we recursively explore the constrained clues to the location of the shovel.
fn part_1<'a>(clues: &mut HashMap<&'a str, Clue<'a>>) -> Option<Point> {
    solve(SHOVEL, clues)
}

fn main() {
    let input = fs::read_to_string(DATA_DAY_07).expect("cannot read");
    let clues = read_input(&input).expect("cannot parse");
    // It is assumed that if multiple clues define the same point that the last one is sufficient to solve.
    // This is not the case for part 2.
    let mut clues: HashMap<&str, Clue<'_>> =
        HashMap::from_iter(clues.into_iter().map(|clue| (clue.name, clue)));
    println!(
        "part 1 {:?}",
        part_1(&mut clues).expect("SHOVEL must be solvable")
    );
}

#[cfg(test)]
mod test {
    use std::{collections::HashMap, fs};

    use crate::{
        Clue, DATA_DAY_07, Point,
        State::{Defined, Midpoint, Offset},
        part_1, read_input,
    };

    const INPUT_SMALL: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_read_input() {
        let read = read_input(INPUT_SMALL).expect("can read");
        let expected = vec![
            Clue::new("A", Defined(Point::new(10_606, 13_707))),
            Clue::new("B", Offset(Point::new(17, -161), "A")),
            Clue::new("C", Offset(Point::new(-91, 60), "D")),
            Clue::new("E", Defined(Point::new(10_379, 13_888))),
            Clue::new("G", Offset(Point::new(0, 0), "H")),
            Clue::new("SHOVEL", Midpoint("F", "C")),
            Clue::new("F", Defined(Point::new(9_960, 13_817))),
            Clue::new("D", Midpoint("E", "B")),
        ];
        assert_eq!(read, expected)
    }

    #[test]
    fn test_part_1_small() {
        let clues = read_input(INPUT_SMALL).expect("can read");
        let mut clues: HashMap<&str, Clue<'_>> =
            HashMap::from_iter(clues.into_iter().map(|clue| (clue.name, clue)));
        assert_eq!(part_1(&mut clues), Some(Point::new(10_185, 13_797)));
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(DATA_DAY_07).expect("cannot read");
        let clues = read_input(&input).expect("cannot parse");
        let mut clues: HashMap<&str, Clue<'_>> =
            HashMap::from_iter(clues.into_iter().map(|clue| (clue.name, clue)));
        assert_eq!(part_1(&mut clues), Some(Point::new(19_811, 18_879)));
    }
}
