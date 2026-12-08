#![feature(core_io)]

use core::io;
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
    fs::{self, File},
    io::{BufWriter, Write},
    ops::Add,
};

use crate::State::{Defined, Midpoint, Offset};

const DATA_DAY_07: &str = "data/day07.txt";
const SHOVEL: &str = "SHOVEL";
const DAY_07_OUT: &str = "data/day07.output.txt";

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

fn part_1<'a>(clues: &mut HashMap<&'a str, Clue<'a>>) -> Option<Point> {
    solve(SHOVEL, clues)
}

fn solve_all<'a>(clues: &mut HashMap<&'a str, Clue<'a>>) {
    let unsolved: Vec<&str> = clues
        .values()
        .filter(|clue| !matches!(clue.state, Defined(_)))
        .map(|clue| clue.name)
        .collect();

    for clue in unsolved {
        solve(clue, clues);
    }
}

fn part_2<'a>(clues: &mut HashMap<&'a str, Clue<'a>>, path: &str) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    for clue in clues.values() {
        if let Defined(Point { x, y }) = clue.state {
            writeln!(writer, "{},{},{}", clue.name, x, y)?;
        }
    }
    writer.flush()?;
    Ok(())
}

fn main() {
    let input = fs::read_to_string(DATA_DAY_07).expect("cannot read");
    let clues = read_input(&input).expect("cannot parse");
    // It is assumed that if multiple clues define the same point that the last one is sufficient to solve.
    let mut clues: HashMap<&str, Clue<'_>> =
        HashMap::from_iter(clues.into_iter().map(|clue| (clue.name, clue)));
    println!(
        "part 1 {:?}",
        part_1(&mut clues).expect("SHOVEL must be solvable")
    );
    let defined = clues
        .values()
        .filter(|clue| matches!(clue.state, Defined(_)))
        .count();
    let total = clues.len();
    println!("{}/{}", defined, total);

    solve_all(&mut clues);
    let defined = clues
        .values()
        .filter(|clue| matches!(clue.state, Defined(_)))
        .count();
    println!("{}/{}", defined, total);

    part_2(&mut clues, DAY_07_OUT).expect("cannot write");
    println!("part 2 wrote output");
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
