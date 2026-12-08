//! In day 08, we are asked to break an insecurely created password.
//!
//! It is created by continuously taking longer and longer slices of a string
//! and appending them in reverse order at the end.
//!
//! In part 1, the problem space is small and we can crack the password by simulating the appendings.
//!
//! In part 2, the seed grows to incredible sizes and we must find a better way of traversing.
//! It turns out that by moving the start index + 1 and the end + 2, the indices can be modeled by
//! the triangle numbers. So, a large portion of the problem space can be skipped by only looking at indices.

use std::fs;
use std::ops::Range;

use nom::Finish;
use nom::IResult;
use nom::Parser;
use nom::bytes::complete::tag;
use nom::character::complete::alpha1;
use nom::character::complete::digit1;
use nom::character::complete::line_ending;
use nom::combinator::map;
use nom::combinator::map_res;
use nom::combinator::opt;
use nom::sequence::delimited;

const DATA_DAY_08: &str = "data/day08.txt";
/// Add 10¹⁴ to the previous password start index.
const PART_2_START: usize = 100_000_000_000_000;

#[derive(Debug, PartialEq)]
struct PasswordSeed<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

impl<'a> PasswordSeed<'a> {
    pub fn new(seed: &'a str, start: usize, length: usize) -> Self {
        Self {
            seed,
            start,
            length,
        }
    }
}

fn parse_usize(input: &str) -> IResult<&str, usize> {
    map_res(digit1, |digits: &str| digits.parse::<usize>()).parse(input)
}

fn read_input(input: &str) -> Result<PasswordSeed<'_>, nom::error::Error<&str>> {
    map(
        (
            delimited(tag("Seed: "), alpha1, line_ending),
            delimited(tag("Password start: "), parse_usize, line_ending),
            delimited(tag("Password length: "), parse_usize, opt(line_ending)),
        ),
        |(seed, start, length)| PasswordSeed::new(seed, start, length),
    )
    .parse(input)
    .finish()
    .map(|(_, seed)| seed)
}

/// In part 1, the problem space is small enough to just simulate the appendings.
fn part_1(seed: &PasswordSeed) -> String {
    let mut i = 0;
    let mut password = seed.seed.bytes().collect::<Vec<u8>>();
    while password.len() < seed.start + seed.length {
        let slice: Vec<u8> = password[i..=2 * i].iter().rev().copied().collect();
        password.extend(slice);
        i += 1;
    }
    String::from_utf8(password[seed.start - 1..seed.start + seed.length - 1].to_vec()).unwrap()
}

fn get_triangle_number(level: usize) -> usize {
    ((level + 1) * level) / 2
}

/// Get the indices
fn get_triangle_indices(level: usize) -> Range<usize> {
    let t = get_triangle_number(level);
    t..t + level + 1
}

fn get_triangle_level(k: usize) -> usize {
    (((1.0 + 8.0 * k as f64).sqrt() - 1.0) / 2.0).floor() as usize
}

/// The indices that must reversed to get the current level.
fn get_paired_indices(level: usize, seed: &str) -> Range<usize> {
    let low = level.saturating_sub(seed.len());
    low..low + level + 1
}

/// Once all characters of the seed have been traversed, further repeats only
/// refer to the previously appended values. Therefore, when backtracking,
/// eventually a slice will be reached that refers back to the original seed.
/// To avoid this, a base case is created that already parsed the seed.
#[derive(Debug, PartialEq)]
struct BaseCase<'a> {
    triangle: Vec<Vec<u8>>,
    seed: &'a str,
}

impl<'a> BaseCase<'a> {
    pub fn new(triangle: Vec<Vec<u8>>, seed: &'a str) -> Self {
        Self { triangle, seed }
    }

    pub fn get(&self, i: usize) -> Option<u8> {
        let level = get_triangle_level(i);
        let level_indices = get_triangle_indices(level);
        let delta = i.checked_sub(level_indices.start)?;
        self.triangle.get(level)?.get(delta).copied()
    }
}

impl<'a> From<&'a str> for BaseCase<'a> {
    fn from(value: &'a str) -> Self {
        let triangle = get_triangle(value);
        Self::new(triangle, value)
    }
}

fn get_triangle(seed: &str) -> Vec<Vec<u8>> {
    let mut triangle = Vec::with_capacity(seed.len());

    let mut password = seed.bytes().collect::<Vec<u8>>();
    while triangle.len() < seed.len() {
        let i = triangle.len();
        let slice: Vec<u8> = password[i..=2 * i].iter().rev().copied().collect();
        password.extend(slice.clone());
        triangle.push(slice);
    }

    triangle
}

/// Every extension of the seed is 1 element longer than the previous,
/// so we can write this as an ever-expanding triangle e.g, for seed `abcde`:
///
/// ```text
/// i     j
/// 0: [ 0,   ]         a
/// 1: [ 1,  2]        c b
/// 2: [ 3,  5]       e d c
/// 3: [ 6,  9]      c a e d
/// 4: [10, 14]     e b c a e
/// 5: [15, 20]    c d e b c a
/// 6: [21, 27]   a c c d e b c
/// 7: [28, 35]  d e a c c d e b
/// 8: [36, 44] b e d e a c c d e
/// ```
///
/// From this, it can be seen that the indices for the bottom levels map as:
///
/// | i | j        | k        |
/// |---|----------|----------|
/// | 5 | [15, 20] | [ 0,  5] |
/// | 6 | [21, 27] | [ 1,  7] |
/// | 7 | [28, 35] | [ 2,  9] |
/// | 8 | [36, 44] | [ 3, 11] |
///
/// with:
/// - `i` the level of the triangle, counted from the top.
/// - `j` the indices of that level, counted from the top.
/// - `k` the indices that need to be reversed to get `j`.
///
/// For which we can construct the following equations:
///
/// - `j(i) = [(i² + i) / 2, (i² + i) / 2 + i)]`
/// - `k(i) = [i - 5, 2i - 5]`
/// - `i(j) = floor(1/2 j² + 1/2 j - i = 0)`
///
/// Where `i(k)` can be computing by flooring the solution to a quadratic equation.
///
/// ```text
/// 1/2 k² + 1/2 - i = 0
/// k = [ -b ± √(b² - 4ac) ] / 2a
///   = [ -1 ± √(1 + 8i) ] / 2
/// ```
///
/// Assuming `k ∈ ℕ` and `i ∈ ℕ`, this can be simplified to:
///
/// ```text
/// k = [ -1 + √(1 + 8i) ] / 2
/// ```
///
/// For any range `j`, we can recursively compute the corresponding level `i`
/// and the source range `k` by chaining:
///
/// ```text
/// j( k( j( k(i) ) ) )
/// ```
fn part_2(seed: &PasswordSeed) -> String {
    let base_case = BaseCase::from(seed.seed);
    // A 1-based index is used.
    let start = seed.start + PART_2_START - 1 - seed.seed.len();

    String::from_utf8(
        (start..start + seed.length)
            .map(|i| solve(i, &base_case))
            .collect::<Vec<u8>>(),
    )
    .expect("cannot parse utf8")
}

fn solve(i: usize, base_case: &BaseCase) -> u8 {
    if let Some(cached) = base_case.get(i) {
        cached
    } else {
        let level = get_triangle_level(i);
        let indices = get_triangle_indices(level);
        let delta = i - indices.start;

        let paired = get_paired_indices(level, base_case.seed);
        let j = paired.end - delta - 1;
        solve(j, base_case)
    }
}

fn main() {
    let input = fs::read_to_string(DATA_DAY_08).expect("cannot read");
    let seed = read_input(&input).expect("cannot parse");
    println!("part 1 {}", part_1(&seed));
    println!("part 2 {}", part_2(&seed));
}

#[cfg(test)]
mod test {

    use std::fs;

    use crate::{
        BaseCase, DATA_DAY_08, PasswordSeed, get_triangle, get_triangle_indices, part_1, part_2,
        read_input,
    };

    const INPUT_SMALL: &str = "Seed: abcde
Password start: 60
Password length: 8";

    fn get_password_seed<'a>() -> PasswordSeed<'a> {
        PasswordSeed {
            seed: "abcde",
            start: 60,
            length: 8,
        }
    }

    #[test]
    fn test_read_input() {
        let read = read_input(INPUT_SMALL).expect("cannot read");
        assert_eq!(read, get_password_seed());
    }

    #[test]
    fn test_part_1_small() {
        assert_eq!(part_1(&get_password_seed()), "dceacbed")
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(DATA_DAY_08).expect("cannot read file");
        let seed = read_input(&input).expect("cannot read seed");
        assert_eq!(part_1(&seed), "vgqwghpqwmbhpqvq")
    }

    #[test]
    fn test_get_triangle_indices() {
        for (level, j) in [
            (0, 0..1),
            (1, 1..3),
            (2, 3..6),
            (3, 6..10),
            (4, 10..15),
            (5, 15..21),
            (6, 21..28),
        ] {
            assert_eq!(get_triangle_indices(level), j)
        }
    }

    fn get_expected_triangle() -> Vec<Vec<u8>> {
        [
            vec!['a'],
            vec!['c', 'b'],
            vec!['e', 'd', 'c'],
            vec!['c', 'a', 'e', 'd'],
            vec!['e', 'b', 'c', 'a', 'e'],
        ]
        .iter()
        .map(|line| line.iter().map(|&ch| ch as u8).collect::<Vec<u8>>())
        .collect::<Vec<Vec<u8>>>()
    }

    #[test]
    fn test_get_triangle() {
        let password_seed = get_password_seed();
        let base_case: Vec<Vec<u8>> = get_triangle(password_seed.seed);
        assert_eq!(base_case, get_expected_triangle());
    }

    #[test]
    fn test_get_base_case() {
        let password_seed = get_password_seed();
        let base_case = BaseCase::from(password_seed.seed);
        // 5 from the length of the seed and 20 from the length of 5 level triangle.
        let expected = BaseCase::new(get_expected_triangle(), password_seed.seed);
        assert_eq!(base_case, expected);
    }

    #[test]
    fn test_part_2_small() {
        assert_eq!(part_2(&get_password_seed()), "edebcaac")
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(DATA_DAY_08).expect("cannot read file");
        let seed = read_input(&input).expect("cannot read seed");
        assert_eq!(part_2(&seed), "mbqpqvgmbhpwqvgm")
    }
}
