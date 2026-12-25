/// Spawn `workers` threads, each sending its index on an mpsc channel.
/// Collect all messages and return them sorted.
pub fn fan_out_in(_workers: usize) -> Vec<usize> {
    // TODO: make a channel, give each thread a clone of the sender, collect from the receiver
    Vec::new()
}
