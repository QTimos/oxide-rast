use std::{
    fs::File,
    path::Path,
    collections::HashMap,
    io::{self, BufReader, Error, prelude::*},
};


pub struct StaticMesh {
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub vz: Vec<f32>,
    pub v_count: usize,

    pub vnx: Vec<f32>,
    pub vny: Vec<f32>,
    pub vnz: Vec<f32>,

    pub vtx: Vec<f32>,
    pub vty: Vec<f32>,
    pub vtz: Vec<f32>,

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

pub struct SubMeshData {
    pub raw_faces: Vec<(u32, u32, u32)>,
    pub face_normals: Vec<(u32, u32, u32)>,
    pub face_texture: Vec<(u32, u32, u32)>,
    pub face_color: Vec<u32>,
}
impl SubMeshData {
    pub fn new(
    ) -> Self {
        Self {
            raw_faces: Vec::new(),
            face_normals: Vec::new(),
            face_texture: Vec::new(),
            face_color: Vec::new(),
        }
    }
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

            vtx: Vec::new(),
            vty: Vec::new(),
            vtz: Vec::new(),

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
        texture: Option<(f32, f32, f32)>,
        color: u32,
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
        if let Some(texture) = texture {
            self.vtx.push(texture.0);
            self.vty.push(texture.1);
            self.vtz.push(texture.2);
        } else {
            self.vtx.push(f32::NAN);
            self.vty.push(f32::NAN);
            self.vtz.push(f32::NAN);
        }
        self.v_colors.push(color);
        self.v_count += 1;

        (self.v_count - 1) as u32
    }

    fn get_vertex(&self, idx: u32) -> Option<(f32, f32, f32)> {
        let i = idx as usize;
        let x = *self.vx.get(i)?;
        let y = *self.vy.get(i)?;
        let z = *self.vz.get(i)?;
        Some((x, y, z))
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
            if let (Some(p0), Some(p1), Some(p2)) = (
                self.get_vertex(face_vertex_indices.0),
                self.get_vertex(face_vertex_indices.1),
                self.get_vertex(face_vertex_indices.2),
            ) {
                let e1 = (p1.0 - p0.0, p1.1 - p0.1, p1.2 - p0.2);
                let e2 = (p2.0 - p0.0, p2.1 - p0.1, p2.2 - p0.2);
                let nx = e1.1 * e2.2 - e1.2 * e2.1;
                let ny = e1.2 * e2.0 - e1.0 * e2.2;
                let nz = e1.0 * e2.1 - e1.1 * e2.0;
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                if len > 1e-8 {
                    self.fnx.push(nx / len);
                    self.fny.push(ny / len);
                    self.fnz.push(nz / len);
                } else {
                    self.fnx.push(0.0);
                    self.fny.push(0.0);
                    self.fnz.push(0.0);
                }
            } else {
                self.fnx.push(0.0);
                self.fny.push(0.0);
                self.fnz.push(0.0);
            }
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

pub fn get_color_from_file<P>(filename: P) -> Result<HashMap<String, u32>, Error>
where P: AsRef<Path> {
    let mut result: HashMap<String, u32> = HashMap::new();
    let lines = read_lines(filename)?;
    for raw_line in lines.map_while(Result::ok) {
        let line = raw_line.trim();
        if line.starts_with("ka ") {
        }
    }
    Ok(result)
}

pub fn parse_obj_file<P>(filename: P) -> Result<Vec<(String, StaticMesh)>, Error>
where P: AsRef<Path> {
    let mut result: Vec<(String, StaticMesh)> = Vec::new();
    let pack = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u32;

    let mut vertices: Vec<(f32, f32, f32)> = Vec::new();
    let mut vertice_colors: Vec<u32> = Vec::new();
    let mut vertex_normals: Vec<(f32, f32, f32)> = Vec::new();
    let mut texture_coords: Vec<(f32, f32, f32)> = Vec::new();

    let mut current_name: String = String::from("Default");
    let mut meshes: HashMap<String, SubMeshData> = HashMap::new();

    let lines = read_lines(filename)?;
    for raw_line in lines.map_while(Result::ok) {
        let line = raw_line.trim();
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
                    pack(coords[3]),
                    pack(coords[4]),
                    pack(coords[5]),
                    );
                if coords.len() == 7 {
                    a = pack(coords[6]);
                }
                let mut color =  a << 24;
                color |= r << 16;
                color |= g << 8;
                color |= b;
                vertice_colors.push(color as u32)
            }
        } else if line.starts_with("vn ") {
            let mut parts = line
                .split_whitespace()
                .skip(1)
                .filter_map(|s| s.parse::<f32>().ok());
            if let (Some(nx), Some(ny), Some(nz)) = (parts.next(), parts.next(), parts.next()) {
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                if len > 1e-8 {
                    vertex_normals.push((nx / len, ny / len, nz / len));
                } else {
                    vertex_normals.push((0.0, 1.0, 0.0))
                }
            }
        } else if line.starts_with("vt ") {
            let coords: Vec<f32> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|s| s.parse::<f32>().ok())
                .collect();
            if coords.len() >= 2 {
                let w = coords.get(2).copied().unwrap_or(0.0);
                texture_coords.push((coords[0], coords[1], w));
            }
        } else if line.starts_with("f ") {
            let resolve_idx = |raw: isize, len: usize| -> Option<u32> {
                if raw == 0 {
                    return None;
                }
                let idx = if raw < 0 {
                    len.checked_add_signed(raw)?
                } else {
                    (raw as usize).checked_sub(1)?
                };
                (idx < len).then_some(idx as u32)
            };

            let face_vertices: Vec<(u32, Option<u32>, Option<u32>)> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|part| {
                    let mut parts = part.split('/');
                    let raw_v = parts.next()?.parse::<isize>().ok()?;
                    let raw_vt = parts.next().and_then(|s| s.parse::<isize>().ok()).unwrap_or(0);
                    let raw_vn = parts.next().and_then(|s| s.parse::<isize>().ok()).unwrap_or(0);

                    let v_idx = resolve_idx(raw_v, vertices.len())?;
                    let vt_idx = resolve_idx(raw_vt, texture_coords.len());
                    let vn_idx = resolve_idx(raw_vn, vertex_normals.len());

                    Some((v_idx, vt_idx, vn_idx))
                })
                .collect();

            let current_sub_mesh = meshes.entry(current_name.clone()).or_insert(SubMeshData::new());
            if face_vertices.len() >= 3 {
                for i in 1..(face_vertices.len() - 1) {
                    current_sub_mesh.raw_faces.push((
                        face_vertices[0].0,
                        face_vertices[i].0,
                        face_vertices[i + 1].0,
                    ));
                    current_sub_mesh.face_texture.push((
                        face_vertices[0].1.unwrap_or(u32::MAX),
                        face_vertices[i].1.unwrap_or(u32::MAX),
                        face_vertices[i + 1].1.unwrap_or(u32::MAX),
                    ));
                    current_sub_mesh.face_normals.push((
                        face_vertices[0].2.unwrap_or(u32::MAX),
                        face_vertices[i].2.unwrap_or(u32::MAX),
                        face_vertices[i + 1].2.unwrap_or(u32::MAX),
                    ));
                }
            }
        } else if line.starts_with("g ") || line.starts_with("o ") {
            let name = line[2..].trim();
            if !name.is_empty() {
                current_name = String::from(name);
            }
        } else if line.starts_with("usemtl") {
        } else if line.starts_with("mtllib") {
        }
    }

    for (n, sub_mesh) in meshes {
        if sub_mesh.raw_faces.is_empty() {
            continue
        }
        let mut mesh = StaticMesh::new();
        let mut unique_verts: HashMap<(u32, u32, u32), u32> = HashMap::new();
        for i in 0..sub_mesh.raw_faces.len() {
            let vert_idx = sub_mesh.raw_faces[i];
            let text_idx = sub_mesh.face_texture[i];
            let normal_idx = sub_mesh.face_normals[i];
            let corners = [
                (vert_idx.0, text_idx.0, normal_idx.0),
                (vert_idx.1, text_idx.1, normal_idx.1),
                (vert_idx.2, text_idx.2, normal_idx.2),
            ];
            let mut unified = [0u32; 3];
            for j in 0..3 {
                let entry = unique_verts.entry(corners[j]).or_insert_with(|| {
                    let verts = vertices[corners[j].0 as usize];
                    let color = vertice_colors[corners[j].0 as usize];
                    let t_index = corners[j].1;
                    let texture: Option<(f32, f32, f32)>;
                    let normal: Option<(f32, f32, f32)>;
                    if t_index != u32::MAX {
                        texture = Some(texture_coords[t_index as usize]);
                    } else {
                        texture = None;
                    }
                    let v_index = corners[j].2;
                    if v_index != u32::MAX {
                        normal = Some(vertex_normals[v_index as usize]);
                    } else {
                        normal = None;
                    }
                    mesh.add_vertex(
                        verts,
                        normal,
                        texture,
                        color,
                    )
                });
                unified[j] = *entry;
            }
            if normal_idx.0 != u32::MAX && normal_idx.1 != u32::MAX && normal_idx.2 != u32::MAX {
                let (n0, n1, n2) = (
                    vertex_normals[normal_idx.0 as usize],
                    vertex_normals[normal_idx.1 as usize],
                    vertex_normals[normal_idx.2 as usize],
                );
                let sum = (n0.0 + n1.0 + n2.0, n0.1 + n1.1 + n2.1, n0.2 + n1.2 + n2.2);
                let len = (sum.0 * sum.0 + sum.1 * sum.1 + sum.2 * sum.2).sqrt();
                if len > 1e-8 {
                    let avg = (sum.0 / len, sum.1 / len, sum.2 / len);
                    mesh.add_face(
                        (unified[0], unified[1], unified[2]),
                        Some(avg),
                        Some(0xFFFFFFFF),
                        );
                } else {
                    mesh.add_face(
                        (unified[0], unified[1], unified[2]),
                        None,
                        Some(0xFFFFFFFF),
                        );
                }
            } else {
                mesh.add_face(
                    (unified[0], unified[1], unified[2]),
                    None,
                    Some(0xFFFFFFFF),
                    );
            }
        }
        result.push((n, mesh));
    }


    // println!("{:?}", vertices);
    // println!("{:?}", face_texture);
    // println!("{:?}", texture_coords);
    Ok(result)
}


fn main() -> Result<(), Error> {
    let mesh: Vec<(String, StaticMesh)> = parse_obj_file("./assets/low-poly-mill.obj")?;

    Ok(())
}
