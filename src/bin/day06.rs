//! In day 06, we get a square rectangular grid of coordinates as a graph.
//!
//! In part 1, we need to determine the value of the middle node.
//! This can be done by running a DFS from all four corners and finding the point equidistant from all.
//!
//! In part 2, we need to compute the correct orientation of the graph given three reference points.
//! This requires transforming the graph onto a 2D matrix and then performing an affine transform.

#![feature(hash_set_entry)]

use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map, hash_set},
    fs,
};

use nom::{
    Finish, IResult, Parser,
    character::complete::{char, digit1, line_ending},
    combinator::{map, map_res},
    multi::separated_list1,
    sequence::separated_pair,
};

const DATA_DAY06: &str = "data/day06.txt";

#[derive(Debug, PartialEq)]
struct Vertex<T> {
    value: T,
    edges: Vec<usize>,
}

impl<T> Vertex<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            edges: vec![],
        }
    }
}

#[derive(Debug, PartialEq)]
struct Graph<T> {
    vertices: Vec<Vertex<T>>,
}

impl<T> Graph<T> {
    pub fn new() -> Self {
        Self { vertices: vec![] }
    }

    pub fn add_vertex(&mut self, vertex: Vertex<T>) -> usize {
        let idx = self.vertices.len();
        self.vertices.push(vertex);
        idx
    }

    pub fn add_edge(&mut self, src: usize, dst: usize) {
        self.vertices[src].edges.push(dst);
    }

    pub fn add_bidirectional_edge(&mut self, src: usize, dst: usize) {
        self.add_edge(src, dst);
        self.add_edge(dst, src);
    }

    pub fn iter_in_insertion_order(&self) -> impl Iterator<Item = &Vertex<T>> {
        self.vertices.iter()
    }
}

impl From<Vec<Connection>> for Graph<usize> {
    fn from(value: Vec<Connection>) -> Self {
        let mut graph = Graph::new();

        let mut value_to_idx = HashMap::<usize, usize>::with_capacity(value.len());
        for connection in value.iter() {
            value_to_idx
                .entry(connection.src)
                .or_insert_with(|| graph.add_vertex(Vertex::new(connection.src)));
            for edge in &connection.dst {
                value_to_idx
                    .entry(*edge)
                    .or_insert_with(|| graph.add_vertex(Vertex::new(*edge)));
            }
        }
        for edge in value.into_iter() {
            for dst in edge.dst {
                // TODO: it is possible that the dst is not yet known. how to add?
                let value_src = value_to_idx.get(&edge.src).expect("unknown src");
                let value_dst = value_to_idx.get(&dst).expect("unknown dst");
                graph.add_bidirectional_edge(*value_src, *value_dst);
            }
        }
        graph
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Connection {
    src: usize,
    dst: Vec<usize>,
}

impl Connection {
    pub fn new(src: usize, dst: Vec<usize>) -> Self {
        Self { src, dst }
    }
}

fn parse_usize(input: &str) -> IResult<&str, usize> {
    map_res(digit1, |digits: &str| digits.parse::<usize>()).parse(input)
}

fn parse_connection(input: &str) -> IResult<&str, Connection> {
    map(
        separated_pair(
            parse_usize,
            char('-'),
            separated_list1(char(','), parse_usize),
        ),
        |(src, dst)| Connection::new(src, dst),
    )
    .parse(input)
}

fn read_input(input: &str) -> Result<Vec<Connection>, nom::error::Error<&str>> {
    separated_list1(line_ending, parse_connection)
        .parse(input)
        .finish()
        .map(|(_, connections)| connections)
}

/// We need to find the middle node of the rectangular square grid.
/// If we find all four corners, which are the only 4 vertices with only 2 edges,
/// we can start 4 simultaneous breadth-first searches, which will all visit the middle node simultaneously.
fn part_1(graph: &Graph<usize>) -> usize {
    let corners: Vec<usize> = graph
        .iter_in_insertion_order()
        .enumerate()
        .filter(|(_, vertex)| vertex.edges.len() == 2)
        .map(|(i, _)| i)
        .collect();

    if corners.len() != 4 {
        panic!("unexepected number of corners: {}", corners.len())
    }

    let mut possibilities: HashSet<usize> = HashSet::from_iter(0..graph.vertices.len());
    let midpoint = f32::sqrt(graph.vertices.len() as f32) as usize - 1;

    for corner in corners {
        let mut distances = HashMap::<usize, usize>::with_capacity(graph.vertices.len());
        distances.insert(corner, 0);

        let mut queue = VecDeque::new();
        queue.push_back(corner);

        while let Some(j) = queue.pop_front() {
            let vertex = &graph.vertices[j];
            let next_distance = distances[&j] + 1;
            for edge in &vertex.edges {
                if let hash_map::Entry::Vacant(entry) = distances.entry(*edge) {
                    entry.insert(next_distance);
                    queue.push_back(*edge);
                }
            }
        }

        let possibilities_from_corner: HashSet<usize> = distances
            .into_iter()
            .filter_map(|(node, distance)| (distance == midpoint).then_some(node))
            .collect();

        possibilities = possibilities
            .intersection(&possibilities_from_corner)
            .cloned()
            .collect();
    }

    graph.vertices[*possibilities.iter().next().unwrap()].value
}

#[derive(Clone, Copy, Default)]
struct Node<T> {
    idx: usize,
    value: T,
}

impl<T> Node<T> {
    pub fn new(idx: usize, value: T) -> Self {
        Self { idx, value }
    }
}

#[derive(Clone, Copy, Default)]
struct Point {
    x: f64,
    y: f64,
}

/// Compute an affine transformation `T(p) = Ap + t` where
/// - `A` is a transformation matrix that can rotate, scale, reflect and shear.
/// - `t` is a translation vector.
///
/// For three source points a unique combination of `A` and `t` can be determined
/// for the corresponding destination points, as long as the original points are not colinear.
fn affine_transform(src: &[Point; 3], dst: &[Point; 3]) -> Option<impl Fn(Point) -> Option<Point>> {
    // Create a temporary coordinate frame with p0 at the origin and p1, p2 the basis vectors.
    // u = [x1 - x0, y1 - y0]
    let u = Point {
        x: src[1].x - src[0].x,
        y: src[1].y - src[0].y,
    };
    // v = [x2 - x0, y2 - y0]
    let v = Point {
        x: src[2].x - src[0].x,
        y: src[2].y - src[0].y,
    };

    // The determinant, using Cramer's rule, of the matrix:
    // [ux vx] [a]   [wx]
    // [uy vy] [b] = [wy]
    // det = ux * vy - uy * vx
    let det = u.x * v.y - u.y * v.x;
    // The points are collinear, so no transformation matrix can be computed.
    if det.abs() < f64::EPSILON {
        return None;
    }

    // x1 - x0, y1 - y0
    let dst_u = Point {
        x: dst[1].x - dst[0].x,
        y: dst[1].y - dst[0].y,
    };
    // x2 - x0, y2 - y0
    let dst_v = Point {
        x: dst[2].x - dst[0].x,
        y: dst[2].y - dst[0].y,
    };
    let src_ori = src[0];
    let dst_ori = dst[0];

    Some(move |p: Point| {
        // w = x' - xo, y' - yo
        let w = Point {
            x: p.x - src_ori.x,
            y: p.y - src_ori.y,
        };

        // a = (wx * vy - wy * vx) / det
        let a = (w.x * v.y - w.y * v.x) / det;
        // b = (ux * wy - wx * uy) / det
        let b = (u.x * w.y - w.x * u.y) / det;

        Some(Point {
            x: dst_ori.x + a * dst_u.x + b * dst_v.x,
            y: dst_ori.y + a * dst_u.y + b * dst_v.y,
        })
    })
}

const PART_2_DST: [Point; 3] = [
    Point { x: 47.0, y: 30.0 },
    Point { x: 29.0, y: 59.0 },
    Point { x: 56.0, y: 35.0 },
];

/// Pick a random corner to be at (0,0).
/// Pick a random neighbor to be the horizontal x-axis.
/// Travel this axis by picking neighbors that have only <= 3 edges.
/// For every node along this axis, iterate over all other nodes, finding one with an edge.
/// Repeat this, replacing the current row.
///
/// Once all points are found, perform an affine transform with the found coordinates.
fn part_2(graph: &Graph<usize>) -> [usize; 2] {
    let corner: usize = graph
        .iter_in_insertion_order()
        .enumerate()
        .filter(|(_, vertex)| vertex.edges.len() == 2)
        .map(|(i, _)| i)
        .next()
        .expect("at least 1 corner");

    let sidelength = f32::sqrt(graph.vertices.len() as f32) as usize;
    let mut grid = vec![vec![Node::<usize>::default(); sidelength]; sidelength];
    grid[0][0] = Node::new(corner, graph.vertices[corner].value);

    let mut visited = HashSet::<usize>::with_capacity(graph.vertices.len());
    visited.insert(corner);

    // Construct the first row (x-axis).
    for y in 1..sidelength {
        let previous = grid[0][y - 1];
        for edge in &graph.vertices[previous.idx].edges {
            if let hash_set::Entry::Vacant(entry) = visited.entry(*edge)
                && graph.vertices[*edge].edges.len() <= 3
            {
                grid[0][y] = Node::new(*edge, graph.vertices[*edge].value);
                entry.insert();
                break;
            }
        }
    }

    dbg!(
        &grid[0]
            .iter()
            .map(|node| node.value)
            .collect::<Vec<usize>>()
    );

    for x in 1..sidelength {
        let (rows_above, rows_from) = grid.split_at_mut(x);
        let previous_row = &rows_above[x - 1];
        let current_row = &mut rows_from[0];

        // Check all neigbors of a previously filled in row.
        // If a previously unvisited node is found, it must be the neigbor in the next row.
        for (y, node) in previous_row.iter().enumerate() {
            for edge in graph.vertices[node.idx].edges.iter() {
                if let hash_set::Entry::Vacant(entry) = visited.entry(*edge) {
                    current_row[y] = Node::new(*edge, graph.vertices[*edge].value);
                    entry.insert();
                    break;
                }
            }
        }
    }

    dbg!(
        &grid[1]
            .iter()
            .map(|node| node.value)
            .collect::<Vec<usize>>()
    );

    let mut src = [Point::default(); 3];
    let mut point = Point::default();

    for (x, row) in grid.iter().enumerate() {
        for (y, node) in row.iter().enumerate() {
            match node.value {
                1..=3 => {
                    src[node.value - 1] = Point {
                        x: x as f64,
                        y: y as f64,
                    }
                }
                2026 => {
                    point = Point {
                        x: x as f64,
                        y: y as f64,
                    }
                }
                _ => {}
            }
        }
    }

    let transform = affine_transform(&src, &PART_2_DST).expect("cannot compute transform");
    let transformed = transform(point).expect("cannot transform");

    [
        transformed.x.round() as usize,
        transformed.y.round() as usize,
    ]
}

fn main() {
    let input = fs::read_to_string(DATA_DAY06).expect("cannot read");
    let connections = read_input(&input).expect("cannot parse");
    let graph = Graph::<usize>::from(connections);
    println!("part 1 {}", part_1(&graph));
    println!("part 2 {:?}", part_2(&graph));
}

#[cfg(test)]
mod test {
    use std::{fs, sync::OnceLock};

    use crate::{Connection, DATA_DAY06, Graph, Vertex, part_1, part_2, read_input};

    /// ```text
    /// 4--9--2
    /// |  |  |
    /// 1--6--5
    /// |  |  |
    /// 3--8--7
    /// ```
    const INPUT_SMALL: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    fn __construct_expected_connections() -> Vec<Connection> {
        vec![
            Connection::new(7, vec![8]),
            Connection::new(6, vec![9, 8]),
            Connection::new(1, vec![4, 6]),
            Connection::new(5, vec![7, 6, 2]),
            Connection::new(9, vec![2, 4]),
            Connection::new(3, vec![1]),
            Connection::new(8, vec![3]),
        ]
    }

    fn expected_connections() -> &'static Vec<Connection> {
        static CONNECTIONS: OnceLock<Vec<Connection>> = OnceLock::new();
        CONNECTIONS.get_or_init(__construct_expected_connections)
    }

    #[test]
    fn test_read_input() {
        let read = read_input(INPUT_SMALL).expect("cannot read");
        assert_eq!(read, *expected_connections())
    }

    #[test]
    fn test_graph_from_connections() {
        let graph = Graph::<usize>::from(expected_connections().clone());
        let expected = Graph {
            vertices: vec![
                Vertex {
                    value: 7,
                    edges: vec![1, 6],
                },
                Vertex {
                    value: 8,
                    edges: vec![0, 2, 8],
                },
                Vertex {
                    value: 6,
                    edges: vec![3, 1, 4, 6],
                },
                Vertex {
                    value: 9,
                    edges: vec![2, 7, 5],
                },
                Vertex {
                    value: 1,
                    edges: vec![5, 2, 8],
                },
                Vertex {
                    value: 4,
                    edges: vec![4, 3],
                },
                Vertex {
                    value: 5,
                    edges: vec![0, 2, 7],
                },
                Vertex {
                    value: 2,
                    edges: vec![6, 3],
                },
                Vertex {
                    value: 3,
                    edges: vec![4, 1],
                },
            ],
        };
        assert_eq!(graph, expected);
    }

    #[test]
    fn test_part_1_small() {
        let graph = Graph::<usize>::from(expected_connections().clone());
        let middle = part_1(&graph);
        assert_eq!(middle, 6);
    }

    #[test]
    fn test_part_1() {
        let input = fs::read_to_string(DATA_DAY06).expect("cannot read");
        let connections = read_input(&input).expect("cannot parse");
        let graph = Graph::<usize>::from(connections);
        let middle = part_1(&graph);
        assert_eq!(middle, 887);
    }

    #[test]
    fn test_part_2() {
        let input = fs::read_to_string(DATA_DAY06).expect("cannot read");
        let connections = read_input(&input).expect("cannot parse");
        let graph = Graph::<usize>::from(connections);
        let coord = part_2(&graph);
        assert_eq!(coord, [30, 53]);
    }
}
