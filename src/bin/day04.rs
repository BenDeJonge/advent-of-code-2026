//! In day 04, we get a list of (partially) illegible barcodes composed out of 6 characters.
//!
//! For part 1, we need to find the shortest repeating sequence that can construct a given barcode.
//! The missing characters can be treated as wildcards. Because all the barcodes are short, the complete
//! problem space can be exhaustively searched.
//!
//! For part 2, we need to solve the same problem but for 1 humongous barcode, requiring an efficient solution.
//! By continuously checking longer and longer subslices of the pattern, we can find a solution in O(n sum_0^l m),
//! with n the length of the barcode and m the length of the pattern.

use std::{fmt::Display, fs, str::FromStr};

use itertools::Itertools;
use strum::{EnumIter, IntoEnumIterator};

const DATA_DAY_04: &str = "data/day04.txt";
const MAX_BARCODE_LENGTH: usize = 8;

#[derive(Debug, EnumIter, PartialEq, Eq, Hash, Clone, Copy)]
enum BarcodeChar {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, PartialEq, Eq)]
struct InvalidBarcodeChar(char);

impl TryFrom<char> for BarcodeChar {
    type Error = InvalidBarcodeChar;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            other => Err(InvalidBarcodeChar(other)),
        }
    }
}

impl From<BarcodeChar> for char {
    fn from(value: BarcodeChar) -> Self {
        match value {
            BarcodeChar::Red => 'r',
            BarcodeChar::Orange => 'o',
            BarcodeChar::Yellow => 'y',
            BarcodeChar::Green => 'g',
            BarcodeChar::Blue => 'b',
            BarcodeChar::Violet => 'v',
        }
    }
}

const INVALID_BARCODE_CHAR: char = '?';

#[derive(Debug, PartialEq)]
struct Barcode(Vec<Option<BarcodeChar>>);

impl Barcode {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            String::from_iter(self.0.iter().map(|barcode_char| match barcode_char {
                Some(ch) => char::from(*ch),
                None => INVALID_BARCODE_CHAR,
            }))
        )
    }
}

impl FromStr for Barcode {
    type Err = InvalidBarcodeChar;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .chars()
            .map(|ch| match ch {
                INVALID_BARCODE_CHAR => Ok(None),
                other => BarcodeChar::try_from(other).map(Some),
            })
            .collect::<Result<Vec<Option<BarcodeChar>>, InvalidBarcodeChar>>()
            // Concise way to turn Ok(vec) into Ok(Barcode(vec)) while preserving the Err(...).
            .map(Self)
    }
}

impl<'a> IntoIterator for &'a Barcode {
    type Item = &'a Option<BarcodeChar>;
    type IntoIter = std::slice::Iter<'a, Option<BarcodeChar>>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

fn read_input(input: &str) -> impl Iterator<Item = Result<Barcode, InvalidBarcodeChar>> {
    input.lines().map(Barcode::from_str)
}

fn generate_barcodes() -> Vec<Vec<Barcode>> {
    (1..MAX_BARCODE_LENGTH)
        .map(|length| {
            (0..length)
                .map(|_| BarcodeChar::iter())
                .multi_cartesian_product()
                .map(|chars| Barcode(chars.into_iter().map(Some).collect()))
                .collect()
        })
        .collect()
}

/// The longest barcode is 8 characters, meaning we only check possible codes up to length 7.
/// There exist "only" ``sum_1^7(x^i) = 335 922`` of these combinations, and many non-unique ones can be discarded.
/// In the worst case, where all possible codes measure 7 characters, only 2 351 454 equality checks are required.
fn check_all_possible_barcodes(barcode: &Barcode, possibilities: &[Vec<Barcode>]) -> usize {
    for length in 1..barcode.len() {
        if possibilities[length - 1].iter().any(|perm| {
            perm.0
                .iter()
                .cycle()
                .zip(barcode)
                .all(|(l, r)| r.is_none() || *r == *l)
        }) {
            return length;
        }
    }
    // No permutation matched, so we return the worst case result.
    barcode.len()
}

/// Find the shortest repeating sequence that can construct a barcode.
/// Since the maximal barcode length L is quite short, we can construct all
/// possible codes of length {1, ... L-1}. We don't need to check L as it is
/// obvious any sequence can be constructed from a repeated pattern of the same length.
fn part_1(barcodes: impl Iterator<Item = Result<Barcode, InvalidBarcodeChar>>) -> usize {
    let possibilities = generate_barcodes();
    barcodes
        // Discard any errors.
        .flatten()
        .map(|barcode| check_all_possible_barcodes(&barcode, &possibilities))
        .sum()
}

fn read_input_part_2(input: &str) -> Result<Barcode, InvalidBarcodeChar> {
    let barcodes = read_input(input).collect::<Result<Vec<Barcode>, InvalidBarcodeChar>>()?;
    Ok(Barcode(
        barcodes.into_iter().flat_map(|barcode| barcode.0).collect(),
    ))
}

/// Since the barcode has now become enormous, exhaustively checking all possible orderings is unfeasible.
/// We can use increasingly longer sections from the front of the code and check these against the remainder,
/// filling in unknown along the way. The first code that makes it all the way to the end is the shortest possible one.
fn part_2(barcode: &Barcode) -> usize {
    'pattern_loop: for period in 1..barcode.len() {
        let mut pattern = barcode.0[0..period].to_vec();

        for (i, actual) in barcode.0.iter().enumerate() {
            let j = i % pattern.len();

            match (actual, pattern[j]) {
                // A blank in the barcode does not give information about the pattern.
                (None, None) | (Some(_), None) => {}
                // Fill in a currently unknown position in the pattern.
                (None, Some(from_barcode)) => {
                    pattern[j] = Some(from_barcode);
                }
                // A mismatch in the pattern means it is wrong.
                (Some(from_pattern), Some(from_barcode)) => {
                    if *from_pattern != from_barcode {
                        continue 'pattern_loop;
                    }
                }
            }
        }
        return period;
    }
    barcode.len()
}

fn main() {
    let input = fs::read_to_string(DATA_DAY_04).expect("cannot read file");
    let barcodes = read_input(&input);
    println!("part 1 {}", part_1(barcodes));

    let barcode = read_input_part_2(&input).expect("invalid barcode");
    println!("part 2 {}", part_2(&barcode));
}

#[cfg(test)]
mod test {
    use std::{fs, str::FromStr, sync::OnceLock};

    use crate::{
        Barcode,
        BarcodeChar::{Blue, Green, Orange, Red, Violet, Yellow},
        DATA_DAY_04, InvalidBarcodeChar, check_all_possible_barcodes, generate_barcodes, part_1,
        part_2, read_input, read_input_part_2,
    };

    /// Create a shared static variable for the whole program lifetime.
    fn possibilities() -> &'static [Vec<Barcode>] {
        static POSSIBILITIES: OnceLock<Vec<Vec<Barcode>>> = OnceLock::new();
        POSSIBILITIES.get_or_init(generate_barcodes)
    }

    const VALID_BARCODE: &str = "roygbv?";
    const INVALID_BARCODE: &str = "royHow did I get here?";

    #[test]
    fn test_parse_input_valid() {
        let parsed = Barcode::from_str(VALID_BARCODE);
        let expected = Ok(Barcode(vec![
            Some(Red),
            Some(Orange),
            Some(Yellow),
            Some(Green),
            Some(Blue),
            Some(Violet),
            None,
        ]));
        assert_eq!(parsed, expected);
    }

    #[test]
    fn test_parse_input_invalid() {
        let parsed = Barcode::from_str(INVALID_BARCODE);
        let expected = Err(InvalidBarcodeChar('H'));
        assert_eq!(parsed, expected);
    }

    #[test]
    fn test_check_barcode_permutations_all_llegible() {
        let barcode = Barcode(vec![Some(Violet), Some(Red), Some(Violet)]);
        assert_eq!(check_all_possible_barcodes(&barcode, possibilities()), 2)
    }

    #[test]
    fn test_check_barcode_permutations_all_illegible() {
        let barcode = Barcode(vec![None, None, None]);
        assert_eq!(check_all_possible_barcodes(&barcode, possibilities()), 1)
    }

    #[test]
    fn test_check_barcode_permutations_1_illegible() {
        let barcode = Barcode(vec![None, Some(Red), Some(Violet)]);
        assert_eq!(check_all_possible_barcodes(&barcode, possibilities()), 2)
    }

    #[test]
    fn test_check_barcode_permutations_score_4() {
        let barcode = Barcode(vec![
            None,
            None,
            Some(Blue),
            Some(Green),
            None,
            Some(Violet),
            None,
            None,
        ]);
        assert_eq!(check_all_possible_barcodes(&barcode, possibilities()), 4)
    }

    #[test]
    fn test_check_barcode_permutations_score_5() {
        let barcode = Barcode(vec![
            Some(Orange),
            None,
            None,
            Some(Violet),
            None,
            None,
            None,
            Some(Yellow),
        ]);
        assert_eq!(check_all_possible_barcodes(&barcode, possibilities()), 5)
    }

    const INPUT_PART_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_part_1_small() {
        let barcodes = read_input(INPUT_PART_1);
        assert_eq!(part_1(barcodes), 16);
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(DATA_DAY_04).expect("cannot read file");
        let barcodes = read_input(&input);
        assert_eq!(part_1(barcodes), 7931);
    }

    #[test]
    fn test_with_repeats() {
        for (input, score) in [
            ("yyvyyv", 3),  // y-y-y
            ("r????rv", 4), // rrvr-rrv
        ] {
            let barcode = &Barcode::from_str(input).unwrap();
            assert_eq!(
                check_all_possible_barcodes(barcode, possibilities()),
                score,
                "{}",
                barcode
            )
        }
    }

    const INPUT_PART_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
    const INPUT_PART_2_FLAT: &str =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn test_read_input_part_2() {
        let barcode = read_input_part_2(INPUT_PART_2);
        let expected = Barcode::from_str(INPUT_PART_2_FLAT);
        assert_eq!(barcode, expected)
    }

    #[test]
    fn test_check_barcode_part_2() {
        let barcode = Barcode::from_str(INPUT_PART_2_FLAT).unwrap();
        // rrovbrgogryybvro
        assert_eq!(part_2(&barcode), 16)
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(DATA_DAY_04).expect("cannot read file");
        let barcode = read_input_part_2(&input).expect("invalid barcode");
        assert_eq!(part_2(&barcode), 1591);
    }
}
