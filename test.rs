struct Vec2 {
    x: f32,
    y: f32,
}

impl Vec2 {
    fn new(x: f32, y: f32) -> Self {
        Self {x: x, y: y}
    }

    fn copy(&mut self) -> Self {
        Self {x: self.x, y: self.y}
    }
}


fn main() {
    let text = String::from("hello");
    let r = text;
    let s = r.clone();
    let vec = Vec2::new(8.2, 9.2);

    let vec_copy = vec.copy();

    let vector: Vec<u32> = 

    println!("{s}");
    println!("{r}");
}
