use std::sync::mpsc;
use std::thread;

pub fn fan_out_in(workers: usize) -> Vec<usize> {
    let (tx, rx) = mpsc::channel();
    for i in 0..workers {
        let tx = tx.clone();
        thread::spawn(move || { let _ = tx.send(i); });
    }
    // The receiver only finishes once every sender is gone, this one included.
    drop(tx);
    let mut out: Vec<usize> = rx.into_iter().collect();
    out.sort();
    out
}
