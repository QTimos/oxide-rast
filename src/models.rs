use std::{
    fs::File,
    path::Path,
    io::{self, BufReader, prelude::*, Error},
};


pub struct StaticMesh {
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub vz: Vec<f32>,
    pub v_count: usize,

    pub vnx: Vec<f32>,
    pub vny: Vec<f32>,
    pub vnz: Vec<f32>,

    pub v_colors: Vec<u32>,

    pub fvi1: Vec<u32>,
    pub fvi2: Vec<u32>,
    pub fvi3: Vec<u32>,
    pub f_count: usize,

    pub fnx: Vec<f32>,
    pub fny: Vec<f32>,
    pub fnz: Vec<f32>,

    pub f_colors: Vec<u32>,
}


impl StaticMesh {
    pub fn new(
    ) -> Self {
        Self {
            vx: Vec::new(),
            vy: Vec::new(),
            vz: Vec::new(),
            v_count: 0,

            vnx: Vec::new(),
            vny: Vec::new(),
            vnz: Vec::new(),

            v_colors: Vec::new(),

            fvi1: Vec::new(),
            fvi2: Vec::new(),
            fvi3: Vec::new(),
            f_count: 0,

            fnx: Vec::new(),
            fny: Vec::new(),
            fnz: Vec::new(),

            f_colors: Vec::new(),
        }
    }

    pub fn add_vertex(
        &mut self,
        vertex: (f32, f32, f32),
        normal: Option<(f32, f32, f32)>,
        color: Option<u32>,
    ) -> u32 {
        self.vx.push(vertex.0);
        self.vy.push(vertex.1);
        self.vz.push(vertex.2);
        if let Some(normal) = normal {
            self.vnx.push(normal.0);
            self.vny.push(normal.1);
            self.vnz.push(normal.2);
        } else {
            self.vnx.push(0.0);
            self.vny.push(0.0);
            self.vnz.push(0.0);
        }
        if let Some(color) = color {
            self.v_colors.push(color);
        } else {
            self.v_colors.push(0xFFFFFFFF);
        }
        self.v_count += 1;

        (self.v_count - 1) as u32
    }

    pub fn add_face(
        &mut self,
        face_vertex_indices: (u32, u32, u32),
        face_normal: Option<(f32, f32, f32)>,
        color: Option<u32>,
    ) -> u32 {
        self.fvi1.push(face_vertex_indices.0);
        self.fvi2.push(face_vertex_indices.1);
        self.fvi3.push(face_vertex_indices.2);
        if let Some(face_normal) = face_normal {
            self.fnx.push(face_normal.0);
            self.fny.push(face_normal.1);
            self.fnz.push(face_normal.2);
        } else {
            self.fnx.push(0.0);
            self.fny.push(0.0);
            self.fnz.push(0.0);
        }
        if let Some(color) = color {
            self.f_colors.push(color);
        } else {
            self.f_colors.push(0xFFFFFFFF);
        }
        self.f_count += 1;

        (self.f_count - 1) as u32
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<BufReader<File>>>
where P: AsRef<Path> {
    let file = File::open(filename)?;
    Ok(BufReader::new(file).lines())
}

fn parse_obj_file<P>(filename: P) -> Result<StaticMesh, Error>
where P: AsRef<Path> {
    let mesh: StaticMesh = StaticMesh::new();
    let pack = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
    let mut vertices: Vec<(f32, f32, f32)> = Vec::new();
    let mut vertice_colors: Vec<u32> = Vec::new();
    // let 
    let lines = read_lines(filename).ok().unwrap();
    for line in lines.map_while(Result::ok) {
        if line.starts_with("v ") {
            let coords: Vec<f32> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|s| s.parse::<f32>().ok())
                .collect();
            if coords.len() == 3 || coords.len() == 4 {
                vertices.push((coords[0], coords[1], coords[2]));
                vertice_colors.push(0xFFFFFFFF)
            } else if coords.len() >= 6 {
                vertices.push((coords[0], coords[1], coords[2]));
                let (mut a, r, g, b) = (
                    255,
                    (coords[3] * 255.0) as u32,
                    (coords[4] * 255.0) as u32,
                    (coords[5] * 255.0) as u32,
                    );
                if coords.len() == 7 {
                    a = (coords[6] * 255.0) as u32
                }
                let mut color =  a << 24;
                color |= r << 16;
                color |= g << 8;
                color |= b;
                vertice_colors.push(color as u32)
            }
        } // else if line.starts_with("vn ") {
        // } else if line.starts_with("vt ") {
        // } else if line.starts_with("f ") {
        // }
        // println!("{}", line);
    }
    println!("{:?}", vertices);
    Ok(mesh)
}


fn main() -> Result<(), Error> {
    let mesh: StaticMesh = parse_obj_file("./assets/low-poly-mill.obj")?;

    Ok(())
}
