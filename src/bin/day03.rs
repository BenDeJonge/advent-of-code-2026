//! In day 03, we need to recursively find the number of squares in a 2D rectangular grid.
//!
//! In the first part, the cardinal directions need to be considered, which allows finding squares through a quick
//! traversal of the diagonal originating from the first found point.
//! In the second part, any rotated square is acceptable. Here, we used simple column vectors to represent the offsets.

#![cfg_attr(test, feature(test))]

use std::{
    fs,
    ops::{Add, Sub},
    path::Path,
};

const DATA_DAY_03: &str = "data/day03.txt";

#[derive(PartialEq, Debug)]
enum Forest {
    Tree,
    Ground,
}

#[derive(Debug, PartialEq)]
struct InvalidForestChar(char);

impl TryFrom<char> for Forest {
    type Error = InvalidForestChar;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree),
            '.' => Ok(Self::Ground),
            other => Err(InvalidForestChar(other)),
        }
    }
}

type ForestMap = Vec<Vec<Forest>>;

fn read_input(input: &str) -> Result<ForestMap, InvalidForestChar> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(Forest::try_from)
                .collect::<Result<Vec<Forest>, InvalidForestChar>>()
        })
        .collect::<Result<Vec<Vec<Forest>>, InvalidForestChar>>()
}

fn find_straight_squares(r: usize, c: usize, forest: &ForestMap) -> usize {
    let rows = forest.len();
    let cols = forest[0].len();
    let available = (rows - r).min(cols - c);

    let mut squares = 0;
    for offset in 1..available {
        let r_square = r + offset;
        let c_square = c + offset;
        let coords = [[r_square, c], [r, c_square], [r_square, c_square]];
        squares += coords
            .into_iter()
            .all(|[r, c]| forest[r][c] == Forest::Tree) as usize;
    }
    squares
}

fn find_squares(forest: &ForestMap, finder: impl Fn(usize, usize, &ForestMap) -> usize) -> usize {
    let mut squares = 0;
    for (r, row) in forest.iter().enumerate() {
        for (c, _spot) in row
            .iter()
            .enumerate()
            .filter(|(_, spot)| **spot == Forest::Tree)
        {
            squares += finder(r, c, forest);
        }
    }
    squares
}

/// When finding a tree, draw three lines outwards to the east, south and southeast.
/// Whenever all three find another tree at the same distance, a square is counted.
fn part_1(forest: &ForestMap) -> usize {
    find_squares(forest, find_straight_squares)
}

#[derive(Clone, Copy, Debug)]
struct Coord {
    r: isize,
    c: isize,
}

impl Coord {
    pub fn new(r: isize, c: isize) -> Self {
        Self { r, c }
    }

    pub fn is_within_bounds(&self, r: usize, c: usize) -> bool {
        (0..r as isize).contains(&self.r) && (0..c as isize).contains(&self.c)
    }
}

impl Add for Coord {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.r + rhs.r, self.c + rhs.c)
    }
}

impl Sub for Coord {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.r - rhs.r, self.c - rhs.c)
    }
}

impl From<[isize; 2]> for Coord {
    fn from(value: [isize; 2]) -> Self {
        Coord::new(value[0], value[1])
    }
}

impl From<[usize; 2]> for Coord {
    fn from(value: [usize; 2]) -> Self {
        Coord::new(value[0] as isize, value[1] as isize)
    }
}

/// Here we will find the top-right node of the square first, as it can never be rotated enough to find another.
/// In all cases, such rotation would make it so the top-right node is found first.
///
/// ```text
///                       0,0     0,1
/// . . x . . . ↗     . . x x x x x
/// . x . x . ↗ .     . . x . . . x
/// x . . . x . . --> . . x . . . x
/// . x . x . . .     . . x . . . x
/// . . x → → → →     . . x x x x x
///                       1,0     1,1
/// ```
///
/// Considering a unit square with points `(0,0)`, `(0, 1)`, `(1, 0)` and `(1, 1)`,
/// it is straightforward to see that the following transformation matrices exist:
/// - `t_(0,1) = [r, c]`
/// - `t_(1,0) = [c, -r]`
/// - `t_(1,1) = [c+r, c-r]`
fn find_rotated_squares(r: usize, c: usize, forest: &ForestMap) -> usize {
    // We first cheaply compute the straight squares in O(n).
    // This allows skipping the r-th row in the loop below.
    let mut squares = find_straight_squares(r, c, forest);

    let rows = forest.len();
    let cols = forest[0].len();
    for (r2, row) in forest.iter().enumerate().skip(r + 1) {
        for (c2, _spot) in row
            .iter()
            .enumerate()
            // We can skip the column where p00 is located.
            // If p01 is there, the square was rotated pi/4, which means we would have found p10 first.
            .skip(c + 1)
            .filter(|(_, spot)| **spot == Forest::Tree)
        {
            let side_length = (r2 - r).max(c2 - c);
            // The non-rotated points of the square pxy.
            // The p00 is (r,c), which is an eigenvalue of the rotation and therefore constant.
            let p01 = Coord::from([r, c + side_length]);
            let p10 = Coord::from([r + side_length, c]);
            let p11 = Coord::new(p10.r, p01.c);

            // The rotated points of the square qxy and their transformation column vectors txy.
            let q01 = Coord::from([r2, c2]);
            let t01 = q01 - p01;
            let t10 = Coord::new(t01.c, -t01.r);
            let q10 = p10 + t10;
            let t11 = t01 + t10;
            let q11 = p11 + t11;

            let is_square = [q10, q11].iter().all(|coord| {
                coord.is_within_bounds(rows, cols)
                    && forest[coord.r as usize][coord.c as usize] == Forest::Tree
            });
            squares += is_square as usize;
        }
    }
    squares
}

/// When finding a tree, we need to find all rotated squares with that tree at the axis of rotation.
/// This means we have to explore the entire section of the forest to the south-east.
fn part_2(forest: &ForestMap) -> usize {
    find_squares(forest, find_rotated_squares)
}

fn main() {
    let input = fs::read_to_string(Path::new(DATA_DAY_03)).expect("cannot open file");
    let forest = read_input(&input).unwrap();
    println!("part 1 {}", part_1(&forest));
    println!("part 2 {}", part_2(&forest));
}

#[cfg(test)]
mod test {
    use std::{fs, path::Path};

    use crate::{
        DATA_DAY_03,
        Forest::{Ground, Tree},
        InvalidForestChar, part_1, part_2, read_input,
    };

    const INPUT_PART_1_1_1: &str = "#...#
.....
.....
.....
#...#";
    const INPUT_PART_1_1_2: &str = ".#..#
.....
.....
.#..#
.....";
    const INPUT_PART_1_1_3: &str = ".....
.....
.##..
.##..
.....";
    const INPUT_PART_1_2_1: &str = "#..#
.##.
.##.
#..#";
    const INPUT_PART_1_2_2: &str = "#...#
.....
..#.#
.....
#.#.#";
    const INPUT_PART_1_2_3: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    const INPUT_PART_1_2_4: &str = ".##..
.##.#
.....
#.##.
..##.";
    const INPUT_PART_1_5: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    const INPUT_PART_1_30: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn test_read_input_valid() {
        let read = read_input(INPUT_PART_1_1_1);
        let expected = Ok(vec![
            vec![Tree, Ground, Ground, Ground, Tree],
            vec![Ground, Ground, Ground, Ground, Ground],
            vec![Ground, Ground, Ground, Ground, Ground],
            vec![Ground, Ground, Ground, Ground, Ground],
            vec![Tree, Ground, Ground, Ground, Tree],
        ]);
        assert_eq!(read, expected)
    }

    #[test]
    fn test_read_input_invalid() {
        let read = read_input("#..Wohzah, what's this?");
        let expected = Err(InvalidForestChar('W'));
        assert_eq!(read, expected)
    }

    #[test]
    fn test_part_1_small_1_square() {
        for input in [INPUT_PART_1_1_1, INPUT_PART_1_1_2, INPUT_PART_1_1_3] {
            let actual = part_1(&read_input(input).unwrap());
            assert_eq!(actual, 1)
        }
    }

    #[test]
    fn test_part_1_small_2_squares() {
        for input in [
            INPUT_PART_1_2_1,
            INPUT_PART_1_2_2,
            INPUT_PART_1_2_3,
            INPUT_PART_1_2_4,
        ] {
            let actual = part_1(&read_input(input).unwrap());
            assert_eq!(actual, 2)
        }
    }

    #[test]
    fn test_part_1_small_5_squares() {
        let actual = part_1(&read_input(INPUT_PART_1_5).unwrap());
        assert_eq!(actual, 5)
    }

    #[test]
    fn test_part_1_small_30_squares() {
        let actual = part_1(&read_input(INPUT_PART_1_30).unwrap());
        assert_eq!(actual, 30)
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(Path::new(DATA_DAY_03)).expect("cannot open file");
        let forest = read_input(&input).unwrap();
        assert_eq!(part_1(&forest), 357);
    }

    const INPUT_PART_2_1_1: &str = "#...#
.....
.....
.....
#...#";
    const INPUT_PART_2_1_2: &str = ".#...
....#
.....
#....
...#.";
    const INPUT_PART_2_1_3: &str = "..#..
.....
#...#
.....
..#..";
    const INPUT_PART_2_1_4: &str = "....#..
.......
#......
.......
......#
.......
..#....";
    const INPUT_PART_2_6_1: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    const INPUT_PART_2_6_2: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    const INPUT_PART_2_196: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part_2_small_1_square() {
        for input in [
            INPUT_PART_2_1_1,
            INPUT_PART_2_1_2,
            INPUT_PART_2_1_3,
            INPUT_PART_2_1_4,
        ] {
            let actual = part_2(&read_input(input).unwrap());
            assert_eq!(actual, 1)
        }
    }

    #[test]
    fn test_part_2_small_6_squares() {
        for input in [INPUT_PART_2_6_1, INPUT_PART_2_6_2] {
            let actual = part_2(&read_input(input).unwrap());
            assert_eq!(actual, 6)
        }
    }

    #[test]
    fn test_part_2_small_196_squares() {
        let actual = part_2(&read_input(INPUT_PART_2_196).unwrap());
        assert_eq!(actual, 196)
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(Path::new(DATA_DAY_03)).expect("cannot open file");
        let forest = read_input(&input).unwrap();
        assert_eq!(part_2(&forest), 1588);
    }
}

#[cfg(test)]
mod bench {
    use std::{fs, hint::black_box};
    extern crate test;
    use crate::{DATA_DAY_03, part_2, read_input};
    use test::Bencher;

    #[bench]
    fn bench_part_2(b: &mut Bencher) {
        let input = fs::read_to_string(DATA_DAY_03).unwrap();
        let forest = read_input(&input).unwrap();
        b.iter(|| part_2(black_box(&forest)));
    }
}
