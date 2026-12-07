//! In day 01, we get a list of product IDs, where we need to find the maximal (part 1) and minimal (part 2) occurences.
//!
//! A straightforward solution is to create a small data structure that can track ids and their counts.
//! A ``HashMap`` would be the most obvious but would require iteration to find the most and least common elements.
//! Instead, I used a simple [Container] struct with a custom ``PartialOrd`` implementation.
//! This can then be stored in a ``BinaryHeap`` in both required orderings, thanks to ``Reverse``.
//! The ``BinaryHeap`` supports ``pop`` to all the elements we need in order.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    error::Error,
    fs,
    num::ParseIntError,
    path::Path,
};

use advent_of_code_2026::parse_lines;

const DATA_DAY_01: &str = "data/day01.txt";

fn main() {
    let input = fs::read_to_string(Path::new(DATA_DAY_01)).expect("cannot open file");
    let values: Vec<u16> = read_input(&input).map(|res| res.unwrap()).collect();
    println!("part 1 {}", part_1(values.iter().copied()).unwrap());
    println!("part 2 {}", part_2(values.iter().copied()).unwrap());
}

fn read_input(input: &str) -> impl Iterator<Item = Result<u16, ParseIntError>> {
    parse_lines::<u16>(input)
}

#[derive(Eq, PartialEq)]
struct Container {
    id: u16,
    count: u16,
}

impl Container {
    pub fn new(id: u16, count: u16) -> Self {
        Self { id, count }
    }
}

impl PartialOrd for Container {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Container {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}

fn get_hashmap(input: impl Iterator<Item = u16>) -> HashMap<u16, u16> {
    let mut map: HashMap<u16, u16> = HashMap::new();
    for value in input {
        map.entry(value)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    map
}

fn get_n_from_heap<T: Ord>(heap: &mut BinaryHeap<T>, n: usize) -> Result<Vec<T>, Box<dyn Error>> {
    let mut vec = Vec::with_capacity(n);
    for _ in 0..n {
        vec.push(heap.pop().ok_or("not enough values in input")?);
    }
    Ok(vec)
}

fn get_id_product(containers: impl IntoIterator<Item = Container>) -> Result<u32, Box<dyn Error>> {
    let mut product: u32 = 1;
    for container in containers {
        product = product
            .checked_mul(container.id.into())
            .ok_or("product overflowed u32")?;
    }
    Ok(product)
}

/// Compute the product of the 3 most common ids.
fn part_1(input: impl Iterator<Item = u16>) -> Result<u32, Box<dyn Error>> {
    let map = get_hashmap(input);
    let mut max_heap =
        BinaryHeap::from_iter(map.iter().map(|(id, count)| Container::new(*id, *count)));

    let max = get_n_from_heap(&mut max_heap, 3)?;
    get_id_product(max)
}

/// Compute the product of the 3 least common ids.
fn part_2(input: impl Iterator<Item = u16>) -> Result<u32, Box<dyn Error>> {
    let map = get_hashmap(input);
    let mut min_heap = BinaryHeap::from_iter(
        map.iter()
            .map(|(id, count)| Reverse(Container::new(*id, *count))),
    );

    let max = get_n_from_heap(&mut min_heap, 3)?
        .into_iter()
        .map(|Reverse(container)| container);
    get_id_product(max)
}

#[cfg(test)]
mod test {
    use std::{fs, num::ParseIntError, path::Path};

    use crate::{DATA_DAY_01, part_1, part_2, read_input};

    const INPUT_SMALL: &str = "57\n57\n55\n57";
    const INPUT: &str =
        "57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn test_read_input() {
        let actual = read_input(INPUT_SMALL).collect::<Vec<Result<u16, ParseIntError>>>();
        let expected: Vec<Result<u16, ParseIntError>> = vec![Ok(57), Ok(57), Ok(55), Ok(57)];
        assert_eq!(actual, expected)
    }

    #[test]
    fn test_part_1_small() {
        let input = read_input(INPUT).map(|value| value.expect("cannot parse"));
        assert_eq!(part_1(input).unwrap(), 186_276)
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(Path::new(DATA_DAY_01)).expect("cannot open file");
        let values = read_input(&input).map(|value| value.expect("cannot parse"));
        assert_eq!(part_1(values).unwrap(), 239_018_234)
    }

    #[test]
    fn test_part_2_small() {
        let input = read_input(INPUT).map(|value| value.expect("cannot parse"));
        assert_eq!(part_2(input).unwrap(), 193_050)
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(Path::new(DATA_DAY_01)).expect("cannot open file");
        let values = read_input(&input).map(|value| value.expect("cannot parse"));
        assert_eq!(part_2(values).unwrap(), 136_246_968)
    }
}
