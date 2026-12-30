use std::f32::consts::PI;
use std::cmp::{ max, min };
use std::collections::HashMap;

#[derive(Clone, Eq, PartialEq, Hash)]
pub enum DirEnum {
    N = 1,
    E = 2,
    S = 4,
    W = 8,
    NONE = 0
}

pub struct Object3D {
    pub xv: Vec<f32>,
    pub yv: Vec<f32>,
    pub zv: Vec<f32>,
    pub count: u32,
    pub edges: HashMap<u32, Vec<u32>>,
    pub triv: Vec<u32>,
    pub tri_count: u32,
    pub position: (f32, f32, f32),
    pub rotation: (f32, f32, f32),
    pub scale: f32,
    pub near_z: f32,
    pub density: f32,
}

impl Object3D {
    pub fn new() -> Self {
        Self {
            xv: Vec::new(),
            yv: Vec::new(),
            zv: Vec::new(),
            count: 0,
            edges: HashMap::new(),
            triv: Vec::new(),
            tri_count: 0,
            position: (0.0, 0.0, 1.0),
            rotation: (0.0, 0.0, 0.0),
            scale: 1.0,
            near_z: 0.9,
            density: 4.4,
        }
    }

    pub fn add_vertex(&mut self, x: f32, y: f32, z: f32) {
        self.xv.push(x);
        self.yv.push(y);
        self.zv.push(z);
        self.edges.insert(self.count, Vec::new());
        self.count += 1;
    }

    pub fn add_triangle(&mut self, vertex1: u32, vertex2: u32, vertex3: u32) {
        self.triv.push(vertex1);
        self.triv.push(vertex2);
        self.triv.push(vertex3);
        self.tri_count += 3;
    }

    pub fn rotate(
        &mut self,
        rotation: (f32, f32, f32),
    ) {
        let (xr, yr, zr) = self.rotation;
        self.rotation = (
            xr+rotation.0,
            yr+rotation.1,
            zr+rotation.2,
            )
    }

    pub fn set_position(&mut self, pos: (f32, f32, f32)) {
        self.position = pos;
    }

    pub fn set_visibility(&mut self, near_z: f32, density: f32) {
        self.near_z = near_z;
        self.density = density;
    }
}

pub struct Engine {
    width: u32,
    height: u32,
    z_buffer: Vec<f32>,
}

impl Engine {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width: width,
            height: height,
            z_buffer: vec![0.0; (width * height) as usize],
        }
    }

    pub fn clear(&mut self, buffer: &mut [u32], color: u32) {
        self.z_buffer.fill(0.0);
        self.draw_rect(
            buffer,
            0, 0,
            self.width, self.height,
            color,
        );
    }

    fn get_argb_form_u32(&mut self, value: u32) -> (u32, u32, u32, u32) {
        let color = ((value >> 24 & 0xFF), (value >> 16 & 0xFF), ((value >> 8 & 0xFF)), (value & 0xFF));
        return color
    }

    fn get_alpha_percentage(&mut self, alpha: u32) -> f32 {
        return alpha as f32 / 255.0
    }

    fn get_u32_from_argb(&mut self, color: (u32, u32, u32, u32)) -> u32 {
        let mut recon = color.0 << 24;
        recon |= color.1 << 16;
        recon |= color.2 << 8;
        recon |= color.3;
        return recon as u32
    }

    fn aplly_alpha(&mut self, fg: u32) -> u32 {
        let bg_color = self.get_argb_form_u32(0xFF000000);
        let fg_color = self.get_argb_form_u32(fg);

        let fg_alpha = self.get_alpha_percentage(fg_color.0);
        let bg_alpha = 1.0 - fg_alpha;
        let fg_blended = (
            ((fg_color.1 as f32 * fg_alpha) as u32),
            ((fg_color.2 as f32 * fg_alpha) as u32),
            ((fg_color.3 as f32 * fg_alpha) as u32),
            );
        let bg_blended = (
            ((bg_color.1 as f32 * bg_alpha) as u32),
            ((bg_color.2 as f32 * bg_alpha) as u32),
            ((bg_color.3 as f32 * bg_alpha) as u32),
            );
        let new_color = (
            (255),
            (fg_blended.0 + bg_blended.0),
            (fg_blended.1 + bg_blended.1),
            (fg_blended.2 + bg_blended.2),
            );
        return self.get_u32_from_argb(new_color);
    }

    fn blend_color_with_bg(&mut self, fg: u32, bg: u32) -> u32 {
        let bg_color = self.get_argb_form_u32(bg);
        let fg_color = self.get_argb_form_u32(fg);

        let fg_alpha = self.get_alpha_percentage(fg_color.0);
        let bg_alpha = 1.0 - fg_alpha;
        let fg_blended = (
            ((fg_color.1 as f32 * fg_alpha) as u32),
            ((fg_color.2 as f32 * fg_alpha) as u32),
            ((fg_color.3 as f32 * fg_alpha) as u32),
            );
        let bg_blended = (
            ((bg_color.1 as f32 * bg_alpha) as u32),
            ((bg_color.2 as f32 * bg_alpha) as u32),
            ((bg_color.3 as f32 * bg_alpha) as u32),
            );
        let new_color = (
            (255),
            (fg_blended.0 + bg_blended.0),
            (fg_blended.1 + bg_blended.1),
            (fg_blended.2 + bg_blended.2),
            );
        return self.get_u32_from_argb(new_color);
    }

    pub fn plot_pixel(
        &mut self,
        buffer: &mut [u32],
        mut x: i32, mut y: i32, z: Option<f32>,
        color: u32,
        steep: bool
    ) {
        if steep {
            (x, y) = (y, x);
        }
        if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return;
        }

        let pi = (y * self.width as i32) + x;
        if let Some(z) = z {
            if z > self.z_buffer[pi as usize] {
                let pixel_color = self.blend_color_with_bg(color, buffer[pi as usize]);
                buffer[pi as usize] = pixel_color;
                self.z_buffer[pi as usize] = z;
            }
        } else {
            let pixel_color = self.blend_color_with_bg(color, buffer[pi as usize]);
            buffer[pi as usize] = pixel_color;
        }
    }

    pub fn draw_rect(
        &mut self,
        buffer: &mut [u32],
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        color: u32,
    ) {
        for dy in 0..height {
            for dx in 0..width {
                let (py, px) = (dy as i32 + y, dx as i32 + x);
                if py >= 0 && py < self.height as i32 && px >= 0 && px < self.width as i32 {
                    self.plot_pixel(buffer, px, py, None, color, false);
                }
            }
        }
    }

    pub fn draw_circle(
        &mut self,
        buffer: &mut [u32],
        cx: i32,
        cy: i32,
        radius: i32,
        color: u32,
    ) {
        let (a, r, g, b) = self.get_argb_form_u32(color);
        let rs: f32 = (radius as f32 + 0.5) * (radius as f32 + 0.5);
        let miny = max(0, cy - radius - 1);
        let maxy = min(self.height as i32 - 1, cy + radius + 1);

        for y in miny..=maxy {
            let y_dist = (y as f32 + 0.5) - cy as f32;
            let y_dist_s = y_dist * y_dist;
            if y_dist_s >= rs { continue }

            let half_width = (rs - y_dist_s).sqrt();

            let left = (cx as f32 + 0.5) - half_width;
            let right = (cx as f32 + 0.5) + half_width;

            let far_left = left.floor() as i32;
            let far_right = right.floor() as i32;

            if far_left == far_right {
                if far_left >= 0 && far_left < self.width as i32 {
                    let cov = right - left;
                    let fg = self.get_u32_from_argb(((a as f32 * cov) as u32, r, g, b));
                    self.plot_pixel(buffer, far_left, y, None, fg, false);
                }
                continue;
            }

            let sx = max(0, far_left + 1);
            let ex = min(self.width as i32, far_right);
            for x in sx..ex {
                self.plot_pixel(buffer, x, y, None, color, false);
            }

            if far_left >= 0 && far_left < self.width as i32 {
                let left_cov = 1.0 - (left - far_left as f32);
                let fg = self.get_u32_from_argb(((a as f32 * left_cov) as u32, r, g, b));
                self.plot_pixel(buffer, far_left, y, None, fg, false);
            }

            if far_right >= 0 && far_right < self.width as i32 {
                let right_cov = right - far_right as f32;
                let fg = self.get_u32_from_argb(((a as f32 * right_cov) as u32, r, g, b));
                self.plot_pixel(buffer, far_right, y, None, fg, false);
            }
        }
    }

    pub fn draw_sliced_circle(
        &mut self,
        buffer: &mut [u32],
        cx: i32,
        cy: i32,
        radius: i32,
        angle: f32,
        dir: DirEnum,
        color: u32,
    ) {
        let (a, r, g, b) = self.get_argb_form_u32(color);

        let half_ang = (angle / 2.0).to_radians();

        let mut dir_map: HashMap<DirEnum, f32> = HashMap::new();
        dir_map.insert(DirEnum::N, -(PI / 2.0));
        dir_map.insert(DirEnum::W, PI);
        dir_map.insert(DirEnum::S, PI / 2.0);
        dir_map.insert(DirEnum::E, 0.0);
        let mouth = dir_map.get(&dir);

        let two_pi = PI * 2.0;
        let half_pi = PI / 2.0;

        let miny = max(0, cy - radius);
        let maxy = min(self.height as i32 - 1, cy + radius);
        let minx = max(0, cx - radius);
        let maxx = min(self.height as i32 - 1, cx + radius);

        for y in miny..=maxy {
            let ys = (y - cy) as f32 * (y - cy) as f32;
            let fy = (y - cy) as f32;
            for x in minx..=maxx {
                let fx = (x - cx) as f32;
                let xs = (x - cx) as f32 * (x - cx) as f32;
                let dist = (xs + ys).sqrt();

                let mut circle_cov = radius as f32 + 0.5 - dist;
                if circle_cov <= 0.0 { continue }
                if circle_cov > 1.0 { circle_cov = 1.0 }

                if let Some(mouth) = mouth {
                    let mut ang = fy.atan2(fx) - mouth;
                    ang = (ang + PI) % two_pi - PI;
                    ang = ang.abs();
                    let s = dist * ((ang.abs() - half_ang).min(half_pi));

                    let mut wedge_cov = s + 0.5;
                    if wedge_cov <= 0.0 { continue }
                    if wedge_cov > 1.0 { wedge_cov = 1.0 }

                    let final_a = (a as f32 * circle_cov * wedge_cov) as i32;
                    if final_a > 0 {
                        let fg = self.get_u32_from_argb((final_a as u32, r, g, b));
                        self.plot_pixel(buffer, x, y, None, fg, false);
                    }
                }
            }
        }
    }

    fn chomp_horizontal_polygon(
        &mut self,
        x: i32, y: i32,
        width: u32, height: u32,
        cut: f32
    ) -> ((i32, i32, i32), (i32, i32, i32), (i32, i32, i32), (i32, i32, i32)) {
        let sect_height = height / 3;
        let cut_width = (width as f32 * cut) as i32;
        return (
            (x + cut_width, x + width as i32 - cut_width, y),
            (x, x + width as i32, y + sect_height as i32),
            (x, x + width as i32, y + 2 * sect_height as i32),
            (x + cut_width, x + width as i32 - cut_width, y + height as i32)
            )
    }


    pub fn draw_horizontal_polygon(
        &mut self,
        buffer: &mut [u32],
        x: i32, y: i32,
        width: u32, height: u32,
        cut: f32,
        color: u32
    ) {
        if cut < 0.1 || cut > 0.4 { return }
        let (l1, l2, l3, l4) = self.chomp_horizontal_polygon(x, y, width, height, cut);

        let left_edge = ((l1.0, l1.2), (l2.0, l2.2));
        let right_edge = ((l1.1, l1.2), (l2.1, l2.2));
        for y in l1.2..l2.2 {
            let y_perc = (y - left_edge.0.1) as f32 / (left_edge.1.1 - left_edge.0.1) as f32;
            let x1 = (left_edge.0.0 as f32 + y_perc * (left_edge.1.0 - left_edge.0.0) as f32).round() as i32;
            let x2 = (right_edge.0.0 as f32 + y_perc * (right_edge.1.0 - right_edge.0.0) as f32).round() as i32;
            for x in x1..=x2 {
                self.plot_pixel(buffer, x, y, None, color, false);
            }
        }

        self.draw_rect(buffer, l2.0, l2.2, (l2.1 - l2.0 + 1) as u32, (l3.2 - l2.2) as u32, color);

        let left_edge = ((l3.0, l3.2), (l4.0, l4.2));
        let right_edge = ((l3.1, l3.2), (l4.1, l4.2));
        for y in l3.2..l4.2 {
            let y_perc = (y - left_edge.0.1) as f32 / (left_edge.1.1 - left_edge.0.1) as f32;
            let x1 = (left_edge.0.0 as f32 + y_perc * (left_edge.1.0 - left_edge.0.0) as f32).round() as i32;
            let x2 = (right_edge.0.0 as f32 + y_perc * (right_edge.1.0 - right_edge.0.0) as f32).round() as i32;
            for x in x1..=x2 {
                self.plot_pixel(buffer, x, y, None, color, false);
            }
        }
    }

    pub fn draw_rasterized_line(
        &mut self,
        buffer: &mut [u32],
        x1: i32, y1: i32,
        x2: i32, y2: i32,
        color: u32,
    ) {
        if x1 == x2 && y1 == y2 {
            return;
        }
        let (a, r, g, b) = self.get_argb_form_u32(color);

        let (mut px1, mut py1, mut px2, mut py2) = (x1, y1, x2, y2);
        let mut steep = false;
        if (py1 - py2).abs() > (px1 - px2).abs() {
            (px1, py1) = (py1, px1);
            (px2, py2) = (py2, px2);
            steep = true;
        }
        if px1 > px2 {
            (px1, py1, px2, py2) = (px2, py2, px1, py1);
        }

        self.plot_pixel(buffer, px1, py1, None, color, steep);
        self.plot_pixel(buffer, px2, py2, None, color, steep);

        let slope = (py2 as f32 - py1 as f32).abs() / (px2 as f32 - px1 as f32);
        let y_step = if py2 > py1 { 1 } else { -1 };
        let mut y = py1;
        let mut err = slope;

        for x in px1 + 1..px2 {
            if err >= 1.0 {
                err -= 1.0;
                y += y_step;
            }

            let primary_alpha = (a as f32 * (1.0 - err)).round() as u32;
            let secondary_alpha = (a as f32 * err).round() as u32;

            let primary_color = self.get_u32_from_argb((primary_alpha, r, g, b));
            let secondary_color = self.get_u32_from_argb((secondary_alpha, r, g, b));

            self.plot_pixel(buffer, x, y, None, primary_color, steep);
            self.plot_pixel(buffer, x, y + y_step, None, secondary_color, steep);

            err += slope;
        }
    }

    pub fn draw_line(
        &mut self,
        buffer: &mut [u32],
        x1: i32, y1: i32, inv_z1: f32,
        x2: i32, y2: i32, inv_z2: f32,
        color: u32,
    ) {
        if x1 == x2 && y1 == y2 {
            return;
        }

        let (mut px1, mut py1, mut pz1, mut px2, mut py2, mut pz2) = (x1, y1, inv_z1, x2, y2, inv_z2);
        let mut steep = false;
        if (py1 - py2).abs() > (px1 - px2).abs() {
            (px1, py1) = (py1, px1);
            (px2, py2) = (py2, px2);
            steep = true;
        }
        if px1 > px2 {
            (px1, py1, pz1, px2, py2, pz2) = (px2, py2, pz2, px1, py1, pz1);
        }

        let bias = 0.00005;
        self.plot_pixel(buffer, px1, py1, Some(pz1 + bias), color, steep);
        self.plot_pixel(buffer, px2, py2, Some(pz2 + bias), color, steep);

        let dx = px2 as f32 - px1 as f32;
        let slope = (py2 as f32 - py1 as f32).abs() / dx;
        let y_step = if py2 > py1 { 1 } else { -1 };
        let mut y = py1;
        let mut err = slope;

        for x in px1 + 1..px2 {
            if err >= 1.0 {
                err -= 1.0;
                y += y_step;
            }

            let t = (x - px1) as f32 / dx;
            let pixel_inv_z = pz1 + t * (pz2 - pz1);

            self.plot_pixel(buffer, x, y, Some(pixel_inv_z + bias), color, steep);

            err += slope;
        }
    }

    pub fn point(&mut self, buffer: &mut [u32], x: f32, y: f32) {
        let s: u32 = 10;
        let (px, py) = self.translate_to_screen_space(x, y);
        self.draw_rect(
            buffer,
            px-(s as i32 /2), py-(s as i32 /2),
            s, s,
            0xFFFF111A
        );
    }
    pub fn translate_to_ndc(&mut self, x: i32, y: i32) -> (f32, f32) {
        let (px, py);
        px = (x as f32 - self.width as f32 / 2.0) / (self.width as f32 / 2.0);
        py = ((y as f32 - self.height as f32 / 2.0) / (self.height as f32 / 2.0)) * -1.0;
        (px, py)
    }
    pub fn translate_to_screen_space(&mut self, x: f32, y: f32) -> (i32, i32) {
        let (px, py);
        px = ((x + 1.0) / 2.0) * self.width as f32;
        py = ((-1.0 * y + 1.0) / 2.0) * self.height as f32;
        (px.round() as i32, py.round() as i32)
    }
    pub fn project(&mut self, x: f32, y: f32, z: f32) -> (f32, f32) {
        return (x / z, y / z)
    }
    pub fn render_3d_mesh(
        &mut self,
        buffer: &mut [u32],
        object: &mut Object3D,
        )
    {
        let mut tmp_vertices: Vec<(f32, f32, f32)> = Vec::new();
        for i in 0..object.count {
            let (mut x, mut y, mut z) = (
                object.xv[i as usize],
                object.yv[i as usize],
                object.zv[i as usize]
                );
            let tmp_y = y;
            y = tmp_y * object.rotation.0.cos() - z * object.rotation.0.sin();
            z = tmp_y * object.rotation.0.sin() + z * object.rotation.0.cos();
            let tmp_x = x;
            x = tmp_x * object.rotation.1.cos() - z * object.rotation.1.sin();
            z = tmp_x * object.rotation.1.sin() + z * object.rotation.1.cos();
            let tmp_x = x;
            x = tmp_x * object.rotation.2.cos() - y * object.rotation.2.sin();
            y = tmp_x * object.rotation.2.sin() + y * object.rotation.2.cos();

            x += object.position.0;
            y += object.position.1;
            z += object.position.2;

            tmp_vertices.push((x, y, z));
        }
        let mut j = 0;
        while j < object.tri_count {
            let triv1 = object.triv[(j+0) as usize];
            let triv2 = object.triv[(j+1) as usize];
            let triv3 = object.triv[(j+2) as usize];
            let (x1, y1, z1) = tmp_vertices[triv1 as usize];
            let (x2, y2, z2) = tmp_vertices[triv2 as usize];
            let (x3, y3, z3) = tmp_vertices[triv3 as usize];

            if z1 <= 0.1 || z2 <= 0.1 || z3 <= 0.1 {
                j += 3;
                continue;
            }

            let (mpx1, mpy1) = self.project(x1, y1, z1);
            let (mpx2, mpy2) = self.project(x2, y2, z2);
            let (mpx3, mpy3) = self.project(x3, y3, z3);
            let tp1 = self.translate_to_screen_space(mpx1, mpy1);
            let tp2 = self.translate_to_screen_space(mpx2, mpy2);
            let tp3 = self.translate_to_screen_space(mpx3, mpy3);
            let point1 = (tp1.0, tp1.1, 1.0 / z1);
            let point2 = (tp2.0, tp2.1, 1.0 / z2);
            let point3 = (tp3.0, tp3.1, 1.0 / z3);

            self.draw_triangle_with_lines(
                buffer,
                object,
                point1,
                point2,
                point3,
                0xFFFFFFFF,
                );
            j += 3;
        }
    }
    pub fn render_3d_object(
        &mut self,
        buffer: &mut [u32],
        object: &mut Object3D,
    ) {
        let mut tmp_vertices: Vec<(f32, f32, f32)> = Vec::new();
        for i in 0..object.count {
            let (mut x, mut y, mut z) = (
                object.xv[i as usize],
                object.yv[i as usize],
                object.zv[i as usize]
                );
            let tmp_y = y;
            y = tmp_y * object.rotation.0.cos() - z * object.rotation.0.sin();
            z = tmp_y * object.rotation.0.sin() + z * object.rotation.0.cos();
            let tmp_x = x;
            x = tmp_x * object.rotation.1.cos() - z * object.rotation.1.sin();
            z = tmp_x * object.rotation.1.sin() + z * object.rotation.1.cos();
            let tmp_x = x;
            x = tmp_x * object.rotation.2.cos() - y * object.rotation.2.sin();
            y = tmp_x * object.rotation.2.sin() + y * object.rotation.2.cos();

            x += object.position.0;
            y += object.position.1;
            z += object.position.2;

            tmp_vertices.push((x, y, z));
        }
        let mut j = 0;
        while j < object.tri_count {
            let triv1 = object.triv[(j+0) as usize];
            let triv2 = object.triv[(j+1) as usize];
            let triv3 = object.triv[(j+2) as usize];
            let (x1, y1, z1) = tmp_vertices[triv1 as usize];
            let (x2, y2, z2) = tmp_vertices[triv2 as usize];
            let (x3, y3, z3) = tmp_vertices[triv3 as usize];

            if z1 <= 0.1 || z2 <= 0.1 || z3 <= 0.1 {
                j += 3;
                continue;
            }

            let (mpx1, mpy1) = self.project(x1, y1, z1);
            let (mpx2, mpy2) = self.project(x2, y2, z2);
            let (mpx3, mpy3) = self.project(x3, y3, z3);
            let tp1 = self.translate_to_screen_space(mpx1, mpy1);
            let tp2 = self.translate_to_screen_space(mpx2, mpy2);
            let tp3 = self.translate_to_screen_space(mpx3, mpy3);
            let point1 = (tp1.0, tp1.1, 1.0 / z1);
            let point2 = (tp2.0, tp2.1, 1.0 / z2);
            let point3 = (tp3.0, tp3.1, 1.0 / z3);
            self.draw_triangle(
                buffer,
                object,
                point1,
                point2,
                point3,
                0xFFFF0000,
                );
            j += 3;
        }
    }

    fn get_triangle_area(
        &mut self,
        vertex1: (f32, f32),
        vertex2: (f32, f32),
        vertex3: (f32, f32),
    ) -> f32 {
        ((vertex3.0 - vertex1.0) * (vertex2.1 - vertex1.1) -
         (vertex3.1 - vertex1.1) * (vertex2.0 - vertex1.0)) as f32
    }
    pub fn draw_triangle_with_lines(
        &mut self,
        buffer: &mut [u32],
        obj: &mut Object3D,
        vertex1: (i32, i32, f32),
        vertex2: (i32, i32, f32),
        vertex3: (i32, i32, f32),
        color: u32,
    ) {
        let A = (vertex1.0 as f32, vertex1.1 as f32);
        let B = (vertex2.0 as f32, vertex2.1 as f32);
        let C = (vertex3.0 as f32, vertex3.1 as f32);
        let area = self.get_triangle_area(A, B, C);
        if area >= 0.0 { return; }
        let inv_area = 1.0 / area;


        let sx = max(0, min(min(vertex1.0, vertex2.0), vertex3.0));
        let ex = min(self.width as i32 - 1, max(max(vertex1.0, vertex2.0), vertex3.0));
        let sy = max(0, min(min(vertex1.1, vertex2.1), vertex3.1));
        let ey = min(self.height as i32 - 1, max(max(vertex1.1, vertex2.1), vertex3.1));
        let z_near = obj.near_z;
        let density = obj.density;
        for y in sy..=ey {
            for x in sx..=ex {
                let P = (x as f32 + 0.5, y as f32 + 0.5);
                let w1 = (self.get_triangle_area(P, B, C)) * inv_area;
                let w2 = (self.get_triangle_area(A, P, C)) * inv_area;
                let w3 = (self.get_triangle_area(A, B, P)) * inv_area;
                if w1 >= 0.0 && w2 >= 0.0 && w3 >= 0.0 {
                    let inv_z = w1 * vertex1.2 + w2 * vertex2.2 + w3 * vertex3.2;
                    let pi = (y * self.width as i32) + x;
                    if inv_z > self.z_buffer[pi as usize] {
                        let view_z = 1.0 / inv_z;
                        let (_, r, g, b) = self.get_argb_form_u32(color);
                        let dist = (view_z - z_near).max(0.0);
                        let alpha = (-density * dist).exp().clamp(0.0, 1.0);
                        let new_color = self.get_u32_from_argb(((alpha * 255.0) as u32, r, g, b));
                        buffer[pi as usize] = self.aplly_alpha(new_color);
                        self.z_buffer[pi as usize] = inv_z;
                    }
                }

            }
        }

        self.draw_line(
            buffer,
            vertex1.0, vertex1.1, vertex1.2,
            vertex2.0, vertex2.1, vertex2.2,
            0xFF000000,
            );
        self.draw_line(
            buffer,
            vertex2.0, vertex2.1, vertex2.2,
            vertex3.0, vertex3.1, vertex3.2,
            0xFF000000,
            );
        self.draw_line(
            buffer,
            vertex3.0, vertex3.1, vertex3.2,
            vertex1.0, vertex1.1, vertex1.2,
            0xFF000000,
            );
    }
    pub fn draw_triangle(
        &mut self,
        buffer: &mut [u32],
        obj: &mut Object3D,
        vertex1: (i32, i32, f32),
        vertex2: (i32, i32, f32),
        vertex3: (i32, i32, f32),
        color: u32,
    ) {
        let A = (vertex1.0 as f32, vertex1.1 as f32);
        let B = (vertex2.0 as f32, vertex2.1 as f32);
        let C = (vertex3.0 as f32, vertex3.1 as f32);
        let area = self.get_triangle_area(A, B, C);
        if area >= 0.0 { return; }
        let inv_area = 1.0 / area;

        let sx = max(0, min(min(vertex1.0, vertex2.0), vertex3.0));
        let ex = min(self.width as i32 - 1, max(max(vertex1.0, vertex2.0), vertex3.0));
        let sy = max(0, min(min(vertex1.1, vertex2.1), vertex3.1));
        let ey = min(self.height as i32 - 1, max(max(vertex1.1, vertex2.1), vertex3.1));
        let z_near = obj.near_z;
        let density = obj.density;
        for y in sy..=ey {
            for x in sx..=ex {
                let P = (x as f32 + 0.5, y as f32 + 0.5);
                let w1 = (self.get_triangle_area(P, B, C)) * inv_area;
                let w2 = (self.get_triangle_area(A, P, C)) * inv_area;
                let w3 = (self.get_triangle_area(A, B, P)) * inv_area;
                if w1 >= 0.0 && w2 >= 0.0 && w3 >= 0.0 {
                    let inv_z = w1 * vertex1.2 + w2 * vertex2.2 + w3 * vertex3.2;
                    let pi = (y * self.width as i32) + x;
                    if inv_z > self.z_buffer[pi as usize] {
                        let view_z = 1.0 / inv_z;
                        let (_, r, g, b) = self.get_argb_form_u32(color);
                        let dist = (view_z - z_near).max(0.0);
                        let alpha = (-density * dist).exp().clamp(0.0, 1.0);
                        let new_color = self.get_u32_from_argb(((alpha * 255.0) as u32, r, g, b));
                        buffer[pi as usize] = self.aplly_alpha(new_color);
                        self.z_buffer[pi as usize] = inv_z;
                    }
                }

            }
        }
    }
}

 
// fn main() {
//     let fg = 0xFFFF0000 as u32;
//     let color1 = ((fg >> 24 & 0xFF), (fg >> 16 & 0xFF), ((fg >> 8 & 0xFF)), (fg & 0xFF));
//     let mut recon = color1.0 << 24;
//     recon |= color1.1 << 16;
//     recon |= color1.2 << 8;
//     recon |= color1.3;
//
//     println!("{:?}", color1);
//     println!("{:x}", recon);
// }
