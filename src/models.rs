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
    }
}











fn main() {
}
