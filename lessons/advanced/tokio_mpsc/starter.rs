/// Use Tokio mpsc to send numbers from multiple tasks and collect them.
/// Return them sorted.
pub async fn fan_in(_workers: usize) -> Vec<usize> {
    // TODO: make a channel, spawn a task per worker that sends its index, collect them all
    Vec::new()
}
