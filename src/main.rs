mod engine;
use std::process::exit;
use minifb::{Key, Window, WindowOptions};
use std::{path::Path, fs::File, io::{self, BufReader, prelude::*}, time::Instant};
use crate::engine::Object3D;


fn read_lines<P>(filename: P) -> io::Result<io::Lines<BufReader<File>>>
where P: AsRef<Path> {
    let file = File::open(filename)?;
    Ok(BufReader::new(file).lines())
}

fn parse_obj_file_into_3d_object<P>(filename: P) -> Object3D
where
    P: AsRef<Path>,
{
    let lines = read_lines(filename).ok().unwrap();
    let mut obj = Object3D::new();

    for line in lines.map_while(Result::ok) {
        let line = line.trim();
        // println!("{}", line);
        if line.starts_with("v ") {
            let coords: Vec<f32> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|s| s.parse::<f32>().ok())
                .collect();

            if coords.len() >= 3 {
                obj.add_vertex(coords[0], coords[1], coords[2]);
            }

        } else if line.starts_with("f ") {
            let face_indices: Vec<u32> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|part| {
                    let v_str = part.split('/').next()?;
                    let idx = v_str.parse::<isize>().ok()?;
                    let zero_based = if idx < 0 {
                        (obj.count as isize + idx) as u32
                    } else {
                        (idx - 1) as u32
                    };
                    Some(zero_based)
                })
                .collect();
            if face_indices.len() >= 3 {
                for i in 1..(face_indices.len() - 1) {
                    obj.add_triangle(face_indices[0], face_indices[i], face_indices[i + 1]);
                }
            }
        }
    }
    obj
}

fn make_cube() -> Object3D {
    let mut points: Object3D = Object3D::new();

    let v0 = (-0.1, -0.1, 0.1);
    let v1 = (0.1, -0.1, 0.1);
    let v2 = (-0.1, 0.1, 0.1);
    let v3 = (0.1, 0.1, 0.1);

    let v4 = (-0.1, -0.1, -0.1);
    let v5 = (0.1, -0.1, -0.1);
    let v6 = (-0.1, 0.1, -0.1);
    let v7 = (0.1, 0.1, -0.1);

    points.add_vertex(v0.0, v0.1, v0.2);
    points.add_vertex(v1.0, v1.1, v1.2);
    points.add_vertex(v2.0, v2.1, v2.2);
    points.add_vertex(v3.0, v3.1, v3.2);

    points.add_vertex(v4.0, v4.1, v4.2);
    points.add_vertex(v5.0, v5.1, v5.2);
    points.add_vertex(v6.0, v6.1, v6.2);
    points.add_vertex(v7.0, v7.1, v7.2);

    points.edges.get_mut(&0).unwrap().extend([1, 2]);
    points.edges.get_mut(&1).unwrap().push(3);
    points.edges.get_mut(&2).unwrap().push(3);
    points.edges.get_mut(&4).unwrap().extend([5, 6]);
    points.edges.get_mut(&5).unwrap().push(7);
    points.edges.get_mut(&6).unwrap().push(7);
    points.edges.get_mut(&0).unwrap().push(4);
    points.edges.get_mut(&1).unwrap().push(5);
    points.edges.get_mut(&2).unwrap().push(6);
    points.edges.get_mut(&3).unwrap().push(7);

    // Front face
    points.add_triangle(0, 1, 3);
    points.add_triangle(0, 3, 2);

    // Back face
    points.add_triangle(5, 4, 6);
    points.add_triangle(5, 6, 7);

    // Top face
    points.add_triangle(2, 3, 7);
    points.add_triangle(2, 7, 6);

    // Bottom face
    points.add_triangle(4, 5, 1);
    points.add_triangle(4, 1, 0);

    // Right face
    points.add_triangle(1, 5, 7);
    points.add_triangle(1, 7, 3);

    // Left face
    points.add_triangle(4, 0, 2);
    points.add_triangle(4, 2, 6);

    points
}


fn main() -> Result<(), Box<dyn std::error::Error>> {
    const WIN_WIDTH: usize = 1500;
    const WIN_HEIGHT: usize = 1500;

    let mut window = Window::new(
        "Window",
        WIN_WIDTH,
        WIN_HEIGHT,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )?;

    window.set_target_fps(60);
    let mut buffer: Vec<u32> = vec![0xFF000000; WIN_WIDTH * WIN_HEIGHT];
    let mut engine = engine::Engine::new(WIN_WIDTH as u32, WIN_HEIGHT as u32);

    let angle: f32 = 0.01;
    let mut last_frame_end = Instant::now();
    // let mut cube: Object3D = make_cube();
    let mut obj: Object3D = parse_obj_file_into_3d_object(String::from("assets/low-poly-mill.obj"));
    obj.set_visibility(148.0, 0.2);
    obj.set_position((0.0, 0.0, 155.0));

    while window.is_open() && !window.is_key_down(Key::Escape) {
        engine.clear(&mut buffer, 0xFF0F111A);

        // engine.draw_triangle(
        //     &mut buffer,
        //     ((WIN_WIDTH as i32 / 2) - 60, (WIN_HEIGHT as i32 / 2) - 50),
        //     ((WIN_WIDTH as i32 / 2) - 50, (WIN_HEIGHT as i32 / 2)),
        //     ((WIN_WIDTH as i32 / 2) + 60, (WIN_HEIGHT as i32 / 2) + 10),
        //     0xFFFF0000,
        //     );
        // cube.rotate((0.0, angle, 0.0));
        obj.rotate((0.0, angle, 0.0));
        engine.render_3d_mesh(&mut buffer, &mut obj);
        // if pos_z > 13.0 {
        //     pos_z -= 0.1;
        // }
        // engine.render_3d_mesh(
        //     &mut buffer,
        //     &mut cube
        //     );

        window.update_with_buffer(&buffer, WIN_WIDTH, WIN_HEIGHT)?;
        let elapsed = last_frame_end.elapsed();
        println!("{}", 1000 / elapsed.as_millis());
        last_frame_end = Instant::now();
    }

    Ok(())
}

