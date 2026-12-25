/// Shapes of different types can share one list as `Box<dyn Shape>`.
pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Circle {
    pub r: f64,
}

pub struct Rect {
    pub w: f64,
    pub h: f64,
}

// TODO: implement Shape for Circle and for Rect

/// Add up the areas of all the shapes.
pub fn sum_areas(_shapes: &[Box<dyn Shape>]) -> f64 {
    // TODO
    0.0
}
