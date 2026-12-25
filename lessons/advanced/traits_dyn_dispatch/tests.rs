use exercise_sandbox::{sum_areas, Circle, Rect, Shape};
use std::f64::consts::PI;

#[test]
fn sums_dyn_areas() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { r: 1.0 }),
        Box::new(Rect { w: 2.0, h: 3.0 }),
    ];
    let sum = sum_areas(&shapes);
    let expected = PI + 6.0;
    assert!((sum - expected).abs() < 1e-9, "expected {expected}, got {sum}");
}

#[test]
fn no_shapes_no_area() {
    assert_eq!(sum_areas(&[]), 0.0);
}
