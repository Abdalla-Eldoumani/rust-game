#[test]
fn collects_from_workers() {
    let expect: Vec<usize> = (0..8).collect();
    assert_eq!(exercise_sandbox::fan_out_in(8), expect);
}
