//! In day05, we get a list of calculator instructions and have to compute the possible results of the calculator.
//!
//! In part 1, the problem scope is limited to at most three instructions, which is small enough to exhaustively explore
//! the complete problem space. All possible orderings of up to three instructions can be modeled in a balanced tree.
//!
//! In part 2, all possible unique solutions up to 9999 need to be computed. This is done in a similar way but the tree
//! must be constructed on demand. At the same time, it is explored in a depth-first search while caching all obtained
//! results, pruning branches that produce a calculation result that has been seen before.

#![cfg_attr(test, feature(test))]
#![feature(hash_set_entry)]

const DATA_DAY_05: &str = "data/day05.txt";
const MICROWAVE_MAX_VALUE: u32 = 9999;

use crate::Instruction::{Append, Divide, Multiply, Octal, Popright, Replace};
use itertools::Itertools;
use nom::{
    Finish, IResult, Parser,
    branch::alt,
    bytes::tag,
    character::{char, complete::digit1},
    combinator::{map, map_res, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use std::{
    collections::{
        HashSet,
        hash_set::Entry::{Occupied, Vacant},
    },
    fs,
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Popright,
}

fn read_input(input: &str) -> Result<Vec<Instruction>, nom::error::Error<&str>> {
    separated_list1(char(' '), parse_instruction)
        .parse_complete(input)
        // Stop parsing and throw away any remaining output.
        .finish()
        .map(|(_, instructions)| instructions)
}

fn parse_u32(input: &str) -> IResult<&str, u32> {
    map_res(digit1, |digits: &str| digits.parse::<u32>()).parse(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    delimited(
        char('['),
        alt((
            value(Octal, tag("oct")),
            value(Popright, tag("bksp")),
            map(
                separated_pair(parse_u32, tag("->"), parse_u32),
                |(src, dst)| Replace(src, dst),
            ),
            map(preceded(char('*'), parse_u32), Multiply),
            map(preceded(char('/'), parse_u32), Divide),
            map(parse_u32, Append),
        )),
        char(']'),
    )
    .parse(input)
}

fn append(value: u32, suffix: u32) -> u32 {
    value * 10 + suffix
}

fn replace(value: u32, src: u32, dst: u32) -> u32 {
    let mut value = value;
    let mut replaced = 0;
    let mut power = 0;
    loop {
        let rightmost = value % 10;
        let digit = { if rightmost == src { dst } else { rightmost } };
        replaced += digit * 10u32.pow(power);
        value /= 10;
        power += 1;
        if value == 0 {
            break;
        }
    }
    replaced
}

/// Continuously divide by the largest power of 8.
fn octal(value: u32) -> u32 {
    let mut value = value;
    let mut octal = 0;
    loop {
        let power = (value as f32).log(8.0).floor() as u32;
        let power_of_8 = 8u32.pow(power);
        octal += value / power_of_8 * 10u32.pow(power);
        value %= power_of_8;
        if value == 0 {
            break;
        }
    }
    octal
}

#[derive(Debug, Clone, Copy)]
struct Microwave {
    pub value: u32,
}

impl Microwave {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn execute(&mut self, instruction: Instruction) -> u32 {
        let result = match instruction {
            Instruction::Append(suffix) => append(self.value, suffix),
            Instruction::Divide(divisor) => self.value / divisor,
            Instruction::Multiply(factor) => self.value * factor,
            Instruction::Octal => octal(self.value),
            Instruction::Popright => self.value / 10,
            Instruction::Replace(src, dst) => replace(self.value, src, dst),
        };
        if result <= MICROWAVE_MAX_VALUE {
            self.value = result;
        }
        self.value
    }
}

#[derive(PartialEq, Debug, Clone)]
struct TreeNode<T> {
    value: T,
    stem: Option<usize>,
    leaves: Vec<usize>,
}

impl<T> TreeNode<T> {
    pub fn new(value: T, stem: Option<usize>) -> Self {
        Self {
            value,
            stem,
            leaves: vec![],
        }
    }
}

#[derive(PartialEq, Debug)]
struct Tree<T> {
    nodes: Vec<TreeNode<T>>,
}

impl<T> Tree<T> {
    pub fn new() -> Self {
        Self { nodes: vec![] }
    }

    /// Insert the node and return the index in the internal array.
    pub fn insert(&mut self, node: TreeNode<T>) -> usize {
        let idx = self.nodes.len();
        if let Some(stem) = node.stem {
            self.nodes[stem].leaves.push(idx);
        }
        self.nodes.push(node);
        idx
    }

    pub fn iter_in_insertion_order(&self) -> impl Iterator<Item = &TreeNode<T>> {
        self.nodes.iter()
    }

    pub fn get_node(&self, index: usize) -> Option<&TreeNode<T>> {
        self.nodes.get(index)
    }
}

/// We are only interested in a limited number of button presses (3) so we can explore the complete space.
fn part_1(instructions: &[Instruction]) -> u32 {
    let mut tree = Tree::new();
    tree.insert(TreeNode::new(Microwave::new(), None));
    let levels = 3;
    let n_nodes = (0..=levels)
        .map(|level| instructions.len().pow(level))
        .sum();

    // The root node is already inserted so ignore the last node.
    for (i, instruction) in (1..n_nodes).zip(instructions.iter().cycle()) {
        let stem = (i - 1) / instructions.len();
        let parent_node = tree
            .get_node(stem)
            .unwrap_or_else(|| panic!("stem must exist {i}"));

        let mut microwave = parent_node.value;
        microwave.execute(*instruction);
        tree.insert(TreeNode::new(microwave, Some(stem)));
    }

    tree.iter_in_insertion_order()
        .map(|node| node.value.value)
        .unique()
        .sum()
}

/// We need to explore every 4-digit number that can be reached.
///
/// This can be efficiently done through a depth-first search with pruning.
/// While searching, all obtained results are cached. Whenever a previously
/// calculated result is obtained again, the search is terminated early.
fn part_2(instructions: &[Instruction]) -> u32 {
    let mut cache: HashSet<u32> = HashSet::new();
    let mut tree = Tree::new();
    tree.insert(TreeNode::new(Microwave::new(), None));

    // Stack-based DFS
    let mut stack = vec![0];
    while let Some(stem) = stack.pop() {
        let parent = tree.get_node(stem).expect("unknown idx").value;
        // Because of DFS, we can skip results that have already been seen.
        match cache.entry(parent.value) {
            Occupied(_) => continue,
            Vacant(entry) => {
                entry.insert();
            }
        }

        for instruction in instructions {
            let mut microwave = parent;
            microwave.execute(*instruction);
            let leaf_node = TreeNode::new(microwave, Some(stem));
            let leaf_idx = tree.insert(leaf_node);
            stack.push(leaf_idx);
        }
    }

    cache.iter().sum()
}

fn main() {
    let input = fs::read_to_string(DATA_DAY_05).expect("cannot read");
    let instructions = read_input(&input).expect("cannot parse");
    // This produces 820 values out of which 92 unique ones.
    // So, hashing could have been worthwhile.
    println!("part 1 {}", part_1(&instructions));
    println!("part 2 {}", part_2(&instructions));
}

#[cfg(test)]
mod test {
    use std::{fs, sync::OnceLock};

    use crate::{
        DATA_DAY_05,
        Instruction::{self, Append, Divide, Multiply, Octal, Popright, Replace},
        Tree, TreeNode, octal, part_1, part_2, read_input, replace,
    };

    const INPUT_SMALL: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    const INSTRUCTIONS_SMALL: [Instruction; 6] = [
        Append(9),
        Multiply(9),
        Divide(2),
        Replace(1, 9),
        Octal,
        Popright,
    ];

    #[test]
    fn test_read_input() {
        let read = read_input(INPUT_SMALL).expect("can read");
        let expected = INSTRUCTIONS_SMALL.to_vec();
        assert_eq!(read, expected)
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace(152, 1, 5), 552);
        assert_eq!(replace(999, 9, 1), 111);
        assert_eq!(replace(999, 1, 9), 999);
        assert_eq!(replace(81, 1, 9), 89);
    }

    #[test]
    fn test_octal() {
        assert_eq!(octal(8000), 17500);
        assert_eq!(octal(1000), 1750);
        assert_eq!(octal(125), 175);
        assert_eq!(octal(8), 10);
        assert_eq!(octal(7), 7);
        assert_eq!(octal(6), 6);
        assert_eq!(octal(5), 5);
        assert_eq!(octal(0), 0);
    }

    fn __construct_expected_nodes() -> [TreeNode<i32>; 9] {
        [
            TreeNode {
                value: 0,
                stem: None,
                leaves: vec![1, 2, 3],
            },
            TreeNode {
                value: 1,
                stem: Some(0),
                leaves: vec![4, 5, 6],
            },
            TreeNode {
                value: 2,
                stem: Some(0),
                leaves: vec![],
            },
            TreeNode {
                value: 3,
                stem: Some(0),
                leaves: vec![7, 8],
            },
            TreeNode {
                value: 4,
                stem: Some(1),
                leaves: vec![],
            },
            TreeNode {
                value: 5,
                stem: Some(1),
                leaves: vec![],
            },
            TreeNode {
                value: 6,
                stem: Some(1),
                leaves: vec![],
            },
            TreeNode {
                value: 7,
                stem: Some(3),
                leaves: vec![],
            },
            TreeNode {
                value: 8,
                stem: Some(3),
                leaves: vec![],
            },
        ]
    }

    fn expected_nodes() -> &'static [TreeNode<i32>; 9] {
        static TREE: OnceLock<[TreeNode<i32>; 9]> = OnceLock::new();
        TREE.get_or_init(__construct_expected_nodes)
    }

    fn __construct_expected_tree() -> Tree<i32> {
        Tree {
            nodes: expected_nodes().to_vec(),
        }
    }

    /// Create a shared static variable for the whole program lifetime.
    ///
    /// ```text
    ///      0
    ///     /|\
    ///    / | \
    ///   1  2  3
    ///  /|\    |\
    /// 4 5 6   7 8
    /// ```
    fn expected_tree() -> &'static Tree<i32> {
        static TREE: OnceLock<Tree<i32>> = OnceLock::new();
        TREE.get_or_init(__construct_expected_tree)
    }

    #[test]
    fn test_tree() {
        let mut tree = Tree::new();
        let nodes = [
            TreeNode::new(0, None),
            TreeNode::new(1, Some(0)),
            TreeNode::new(2, Some(0)),
            TreeNode::new(3, Some(0)),
            TreeNode::new(4, Some(1)),
            TreeNode::new(5, Some(1)),
            TreeNode::new(6, Some(1)),
            TreeNode::new(7, Some(3)),
            TreeNode::new(8, Some(3)),
        ];
        for node in nodes {
            tree.insert(node);
        }
        let expected = expected_tree();
        assert_eq!(*expected, tree);
    }

    #[test]
    fn test_tree_iter_insertion_order() {
        let tree = expected_tree();
        let order = tree.iter_in_insertion_order();
        let expected = expected_nodes().iter();
        assert!(order.eq(expected))
    }

    #[test]
    fn test_part_1_small() {
        assert_eq!(part_1(&INSTRUCTIONS_SMALL), 4_268);
    }

    #[test]
    fn test_part_2_small() {
        assert_eq!(part_2(&INSTRUCTIONS_SMALL), 35_332_647);
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(DATA_DAY_05).expect("cannot read");
        let instructions = read_input(&input).expect("cannot parse");
        assert_eq!(part_1(&instructions), 25_445);
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(DATA_DAY_05).expect("cannot read");
        let instructions = read_input(&input).expect("cannot parse");
        assert_eq!(part_2(&instructions), 38_265_882);
    }
}

#[cfg(test)]
mod bench {
    use crate::{DATA_DAY_05, part_2, read_input};
    use std::{fs, hint::black_box};
    extern crate test;
    use test::Bencher;

    #[bench]
    fn bench_part_2(b: &mut Bencher) {
        let input = fs::read_to_string(DATA_DAY_05).expect("cannot read");
        let instructions = read_input(&input).expect("cannot parse");
        b.iter(|| part_2(black_box(&instructions)));
    }
}
