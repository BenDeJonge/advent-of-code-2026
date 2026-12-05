use itertools::Itertools;

use crate::Instruction::{Append, Divide, Multiply, Octal, Popright, Replace};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Popright,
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

#[derive(Debug, Clone)]
struct Microwave {
    pub value: u32,
    instructions: Vec<Instruction>,
}

impl Microwave {
    pub fn new() -> Self {
        Self {
            value: 0,
            instructions: vec![],
        }
    }

    fn append(&mut self, value: u32) {
        self.value = self.value * 10 + value;
    }

    fn multiply(&mut self, value: u32) {
        self.value *= value;
    }

    fn divide(&mut self, value: u32) {
        self.value /= value;
    }

    fn replace(&mut self, src: u32, dst: u32) {
        self.value = replace(self.value, src, dst);
    }

    fn octal(&mut self) {
        self.value = octal(self.value);
    }

    fn popright(&mut self) {
        self.value /= 10;
    }

    pub fn execute(&mut self, instruction: Instruction) -> u32 {
        match instruction {
            Instruction::Append(value) => self.append(value),
            Instruction::Divide(value) => self.divide(value),
            Instruction::Multiply(value) => self.multiply(value),
            Instruction::Octal => self.octal(),
            Instruction::Popright => self.popright(),
            Instruction::Replace(src, dst) => self.replace(src, dst),
        }
        self.instructions.push(instruction);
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

    pub fn insert(&mut self, node: TreeNode<T>) {
        let idx = self.nodes.len();
        if let Some(stem) = node.stem {
            self.nodes[stem].leaves.push(idx);
        }
        self.nodes.push(node);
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

        let mut microwave = parent_node.value.clone();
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
/// While searching, all obtained results are cached. Whenever a previously calculated result is obtained again,
/// the search is terminated early.
fn part_2(instructions: &[Instruction]) -> u32 {
    todo!()
}

fn main() {
    let instructions = [
        Octal,
        Replace(1, 9),
        Append(9),
        Divide(3),
        Replace(0, 5),
        Multiply(9),
        Popright,
        Multiply(7),
        Append(4),
    ];
    // This produces 820 values out of which 92 unique ones.
    // Hashing will be worthwhile.
    println!("part 1 {}", part_1(&instructions))
}

#[cfg(test)]
mod test {
    use std::sync::OnceLock;

    use crate::{
        Instruction::{Append, Divide, Multiply, Octal, Popright, Replace},
        Tree, TreeNode, octal, part_1, replace,
    };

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
    fn test_part_1() {
        // This produces 259 values out of which 22 unique.
        // Hashing or dynamic programming will be worthwhile.
        let instructions = [
            Append(9),
            Multiply(9),
            Divide(2),
            Replace(1, 9),
            Octal,
            Popright,
        ];
        let actual = part_1(&instructions);
        assert_eq!(actual, 4268);
    }
}
