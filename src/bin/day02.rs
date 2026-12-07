//! In day 02, we need to find the distance a robot can travel given a list of colored waypoints.
//!
//! The waypoints are an infinite cyclical sequence of RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET.
//! So, we can use some modular arithmetic on the indices of these waypoints in a enum.
//! Since modulus is mathematically ill-defined for negative numbers, we use ``rem_euclid``.
//!
//! For part 1, we simple count the distance the robot will travel given the input.
//! For part 2, we need to rearrange the input such that the distance is maximal.
//! No complicated search algorithm needs to be written as the simple greedy solution is optimal.
use std::{collections::HashMap, fs, iter, path::Path};

use strum::{EnumCount, EnumIter, IntoEnumIterator};

const DATA_DAY_02: &str = "data/day02.txt";

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumCount, EnumIter)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

#[derive(PartialEq, Debug)]
struct InvalidWaypoint(char);

fn read_input(input: &str) -> impl Iterator<Item = Result<Waypoint, InvalidWaypoint>> {
    input.trim().chars().map(Waypoint::try_from)
}

impl TryFrom<char> for Waypoint {
    type Error = InvalidWaypoint;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            ch => Err(InvalidWaypoint(ch)),
        }
    }
}

impl Waypoint {
    pub fn distance(&self, other: &Self) -> usize {
        if other == self {
            Waypoint::COUNT
        } else {
            (*other as i32 - *self as i32).rem_euclid(Waypoint::COUNT as i32) as usize
        }
    }
}

/// Compute the distance the robot will travel given the waypoints.
fn part_1<'a>(waypoints: impl Iterator<Item = &'a Waypoint>) -> u32 {
    let mut current = Waypoint::Red;
    waypoints.fold(0, |mut acc, next| {
        acc += current.distance(next) as u32;
        current = *next;
        acc
    })
}

/// Reorder the waypoints such that the traveled distance is maximal.
fn part_2(waypoints: &[Waypoint]) -> usize {
    let mut counts: HashMap<&Waypoint, usize> = HashMap::with_capacity(Waypoint::COUNT);
    for waypoint in waypoints {
        counts
            .entry(waypoint)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    // By iterating in reverse order after the reds, we ensure the maximal distance.
    // E.g. the furthest you can travel from VIOLET is VIOLET but the second furthest is BLUE.
    // This is a simple greedy algorithm: always take the biggest possible step.
    let mut waypoints = Waypoint::iter();
    let first = waypoints.next().expect("at least 1 waypoint in the enum");
    let ordered = iter::once(first).chain(waypoints.rev());

    let mut current = first;
    let mut distance = 0;
    for waypoint in ordered {
        if let Some(n) = counts.get(&waypoint)
            && *n > 0
        {
            distance += current.distance(&waypoint);
            distance += Waypoint::COUNT * (n - 1);
            current = waypoint;
        }
    }
    distance
}

fn main() {
    let input = fs::read_to_string(Path::new(DATA_DAY_02)).expect("cannot open file");
    let values: Vec<Waypoint> = read_input(&input).map(|res| res.unwrap()).collect();
    println!("part 1 {}", part_1(values.iter()));
    println!("part 2 {}", part_2(&values));
}

#[cfg(test)]
mod test {
    use std::{fs, path::Path};

    use strum::EnumCount;

    use crate::{DATA_DAY_02, InvalidWaypoint, Waypoint, part_1, part_2, read_input};

    #[test]
    fn test_enum_count() {
        #[derive(EnumCount)]
        enum _TestEnum {
            _One,
            _Two,
            _Three,
        }

        assert_eq!(_TestEnum::COUNT, 3)
    }

    #[test]
    fn test_mod_arithmatic_with_negative_numbers() {
        assert_eq!((1i32).rem_euclid(6), 1);
        assert_eq!((0i32).rem_euclid(6), 0);
        assert_eq!((0i32 - 1i32).rem_euclid(6), 5);
    }

    const INPUT: &str = "obbvb";

    #[test]
    fn test_read_input() {
        let actual = read_input(INPUT).collect::<Vec<Result<Waypoint, InvalidWaypoint>>>();
        let expected: Vec<Result<Waypoint, InvalidWaypoint>> = vec![
            Ok(Waypoint::Orange),
            Ok(Waypoint::Blue),
            Ok(Waypoint::Blue),
            Ok(Waypoint::Violet),
            Ok(Waypoint::Blue),
        ];
        assert_eq!(actual, expected)
    }

    #[test]
    fn test_part1_small() {
        assert_eq!(
            part_1(
                [
                    Waypoint::Orange,
                    Waypoint::Blue,
                    Waypoint::Blue,
                    Waypoint::Violet,
                    Waypoint::Blue,
                ]
                .iter()
            ),
            16,
        )
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(Path::new(DATA_DAY_02)).expect("cannot open file");
        let values: Vec<Waypoint> = read_input(&input).map(|res| res.unwrap()).collect();
        assert_eq!(part_1(values.iter()), 3790);
    }

    #[test]
    fn test_part_2_small() {
        assert_eq!(
            part_2(&[
                Waypoint::Red,
                Waypoint::Yellow,
                Waypoint::Blue,
                Waypoint::Red,
                Waypoint::Yellow,
                Waypoint::Blue
            ]),
            32
        );
        assert_eq!(
            part_2(&[
                Waypoint::Violet,
                Waypoint::Red,
                Waypoint::Violet,
                Waypoint::Blue,
                Waypoint::Violet,
                Waypoint::Green
            ]),
            33
        );
        assert_eq!(
            part_2(&[
                Waypoint::Green,
                Waypoint::Red,
                Waypoint::Orange,
                Waypoint::Orange,
                Waypoint::Violet,
                Waypoint::Yellow,
                Waypoint::Yellow,
                Waypoint::Orange,
                Waypoint::Yellow,
                Waypoint::Orange,
            ]),
            55
        );
        assert_eq!(
            part_2(&[
                Waypoint::Red,
                Waypoint::Orange,
                Waypoint::Yellow,
                Waypoint::Green,
                Waypoint::Blue,
                Waypoint::Violet,
                Waypoint::Red,
                Waypoint::Orange,
                Waypoint::Yellow,
                Waypoint::Green,
                Waypoint::Blue,
                Waypoint::Violet,
                Waypoint::Red,
                Waypoint::Orange,
                Waypoint::Yellow,
                Waypoint::Green,
                Waypoint::Blue,
                Waypoint::Violet,
            ]),
            103
        );
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(Path::new(DATA_DAY_02)).expect("cannot open file");
        let values: Vec<Waypoint> = read_input(&input).map(|res| res.unwrap()).collect();
        assert_eq!(part_2(&values), 6409);
    }
}
