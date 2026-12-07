use std::fs::File;
use std::io::{BufWriter, Write};

#[derive(Clone,Copy)]
struct Point {
    x: f32,
    y: f32,
    z: f32,
}

type Triangle = [Point; 3];


struct Mesh {
    mesh: Vec<Triangle>,
}

impl Mesh {
    fn new() -> Self {
        Self {
            mesh: Vec::new(),
        }
    }
}

fn load_mesh(filename: &str) -> Mesh {
    let contents = std::fs::read_to_string(filename)
        .unwrap_or_else(|error| panic!("failed to read mesh file '{filename}': {error}"));
    let mut values = contents.split_whitespace();
    let triangle_count = values
        .next()
        .expect("mesh file is missing its triangle count")
        .parse::<usize>()
        .unwrap_or_else(|error| panic!("invalid triangle count in '{filename}': {error}"));
    
    let mut mesh = Mesh::new();

    for t in 0..triangle_count {
        let mut temp_triangle = Vec::new();
        for p in 0..3 {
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
            temp_triangle.push(Point{x,y,z});
        }
        mesh.mesh.push([temp_triangle[0], temp_triangle[1], temp_triangle[2]]);
    }
    mesh
}


fn main() {
    let mesh = load_mesh("bunny.txt");
    
}
