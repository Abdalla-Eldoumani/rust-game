#[tokio::test]
async fn collects_from_tasks() {
    assert_eq!(exercise_sandbox::fan_in(6).await, vec![0, 1, 2, 3, 4, 5]);
}
