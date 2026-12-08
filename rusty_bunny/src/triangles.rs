use std::cmp::Ordering;
use std::collections::HashMap;

const FRACTION_LENGTH_AFTER_COMA: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
struct Point {
    x: i32,
    y: i32,
    z: i32,
}

impl Point {

    fn from_f32(x: f32, y: f32, z: f32) -> Self {
        let multiplier = 10f64.powi(FRACTION_LENGTH_AFTER_COMA);
        Self {
            x: (x as f64 * multiplier) as i32,
            y: (y as f64 * multiplier) as i32,
            z: (z as f64 * multiplier) as i32,
        }
    }
    fn origo_dist(&self) -> i32 {
        ((self.x as i64).pow(2) + (self.y as i64).pow(2) + (self.y as i64).pow(2)).isqrt() as i32
    }
}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.origo_dist().partial_cmp(&other.origo_dist())
    }

    fn lt(&self, other: &Self) -> bool {
        self.origo_dist() < other.origo_dist()
    }

    fn le(&self, other: &Self) -> bool {
        self.origo_dist() <= other.origo_dist()
    }

    fn gt(&self, other: &Self) -> bool {
        self.origo_dist() > other.origo_dist()
    }

    fn ge(&self, other: &Self) -> bool {
        self.origo_dist() >= other.origo_dist()
    }
}

type Triangle = [Point; 3];

#[derive(Debug)]
struct Arc {
    to: usize,
    weight: i32,
}
impl Arc {
    fn new(graph: &BunnyGraph, from: usize, to: usize) -> Self {
        let c1 = graph.graph[from].centroid();
        let c2 = graph.graph[to].centroid();
        let weight = ((c1.x - c2.x).pow(2) + (c1.y - c2.y).pow(2) + (c1.z - c2.z).pow(2)).isqrt();

        Self {
            to,
            weight,
        }
    }
}

#[derive(Hash, Eq, PartialEq)]
struct Edge {
    p1: Point,
    p2: Point,
}

impl Edge {
    fn new(p1: Point, p2: Point) -> Self {
        if p1 < p2 {
            Self {
                p1,
                p2
            }
        } else {
            Self {
                p1: p2,
                p2: p1,
            }
        }
    }
}

#[derive(Debug)]
struct TriangleNode {
    triangle: Triangle,
    edges: Vec<Arc>,
}

impl TriangleNode {
    fn new(from: Triangle) -> Self {
        Self {
            triangle: from,
            edges: Vec::new(),
        }
    }

    fn centroid(&self) -> Point {
        let x = (self.triangle[0].x + self.triangle[1].x + self.triangle[2].x)/3;
        let y = (self.triangle[0].y + self.triangle[1].y + self.triangle[2].y)/3;
        let z = (self.triangle[0].z + self.triangle[1].z + self.triangle[2].z)/3;

        Point {
            x,
            y,
            z,
        }
    }
}

struct  BunnyGraph {
    graph: Vec<TriangleNode>,
}

impl BunnyGraph {
    fn new(from: Vec<Triangle>) -> Self {
        let mut graph = Self {
            graph: Vec::new(),
        };
        let mut edges_set: HashMap<Edge, usize> = HashMap::new();

        for (i, triangle) in from.iter().enumerate() {
            graph.graph.push(TriangleNode::new(*triangle));

            let edge1 = Edge::new(triangle[0], triangle[1]);
            let edge2 = Edge::new(triangle[1], triangle[2]);
            let edge3 = Edge::new(triangle[2], triangle[0]);

            if let Some(neighbour) = edges_set.get(&edge1) {
                let new_arc = Arc::new(&graph, i, *neighbour);
                graph.graph[i].edges.push(new_arc);
                let new_arc = Arc::new(&graph, *neighbour, i);
                graph.graph[*neighbour].edges.push(new_arc);

            } else {
                edges_set.insert(edge1, i);
            }
            if let Some(neighbour) = edges_set.get(&edge2) {
                let new_arc = Arc::new(&graph, i, *neighbour);
                graph.graph[i].edges.push(new_arc);
                let new_arc = Arc::new(&graph, *neighbour, i);
                graph.graph[*neighbour].edges.push(new_arc);
            } else {
                edges_set.insert(edge2, i);
            }
            if let Some(neighbour) = edges_set.get(&edge3) {
                let new_arc = Arc::new(&graph, i, *neighbour);
                graph.graph[i].edges.push(new_arc);
                let new_arc = Arc::new(&graph, *neighbour, i);
                graph.graph[*neighbour].edges.push(new_arc);
            } else {
                edges_set.insert(edge3, i);
            }
        }
        graph
    }
}

fn load_mesh(filename: &str) -> Vec<Triangle> {
    let contents = std::fs::read_to_string(filename)
        .unwrap_or_else(|error| panic!("failed to read mesh file '{filename}': {error}"));
    let mut values = contents.split_whitespace();
    let triangle_count = values
        .next()
        .expect("mesh file is missing its triangle count")
        .parse::<usize>()
        .unwrap_or_else(|error| panic!("invalid triangle count in '{filename}': {error}"));
    
    let mut graph = Vec::new();

    for _ in 0..triangle_count {
        let mut temp_triangle = Vec::new();
        for _ in 0..3 {
            let x = values
                .next()
                .expect("mesh file is missing a vertex coordinate")
                .parse::<f32>()
                .expect("mesh vertex coordinate is not a valid number");
            let y = values
                .next()
                .expect("mesh file is missing a vertex coordinate")
                .parse::<f32>()
                .expect("mesh vertex coordinate is not a valid number");
            let z = values
                .next()
                .expect("mesh file is missing a vertex coordinate")
                .parse::<f32>()
                .expect("mesh vertex coordinate is not a valid number");
            temp_triangle.push(Point::from_f32(x,y,z));
        }
        graph.push([temp_triangle[0], temp_triangle[1], temp_triangle[2]]);
    }
    graph
}

fn days_to_rusty_bunny(graph: &BunnyGraph, from: usize) -> usize {
    assert!(graph.graph.len() > from, "The patient zero index is out of bounds!");
    let mut rusty = vec![false; graph.graph.len()];
    let patient0 = vec![from];

    bfs_spread(graph, &mut rusty, patient0)
}

fn bfs_spread(graph: &BunnyGraph, rusty: &mut Vec<bool>, currents: Vec<usize>) -> usize {
    if currents.is_empty() { return 0; }

    let mut new_level = Vec::new();
    for node in currents {
        for arc in &graph.graph[node].edges {
            if !rusty[arc.to] {
                rusty[arc.to] = true;
                new_level.push(arc.to)
            }
        }
    }
    bfs_spread(graph, rusty, new_level) + 1
}

/*fn weighted_spread(graph: &BunnyGraph, from: usize) -> Vec<usize> {
    let mut order = Vec::new();
    let mut remaining = Vec::new();
    let mut rust = vec![false; graph.graph.len()];
    let mut current = from;

    loop {
        let mut next = current;
        for arc in graph.graph[current].edges {
            if !rust[arc.to] {
                rust[arc.to] = true;
                if next == current {
                    next = arc.to;
                } else {
                    remaining.push(arc.to);
                }
            }
        }
        if next == current {
            let Some(node) = remaining.pop() else {
                break
            };
            current = node;
        }
    }

    todo!()
}*/

fn luckiest_unluckiest(graph: &BunnyGraph) -> ((usize, usize), (usize, usize)) {
    let mut min: usize = 0;
    let mut min_val: usize = usize::MAX;
    let mut max: usize = 0;
    let mut max_val: usize = 0;

    for node in 0..graph.graph.len() {
        let time = days_to_rusty_bunny(graph, node);
        if time < min_val {
            min = node;
            min_val = time;
        }
        if time > max_val {
            max = node;
            max_val = time;
        }
    }

    ((min, min_val),(max, max_val))
}

pub fn main() {
    let mesh = load_mesh("bunny.txt");
    let graph = BunnyGraph::new(mesh);
    println!("{:?}", luckiest_unluckiest(&graph));
}
