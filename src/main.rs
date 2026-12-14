use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let workers_count = 4;
    let jobs_count = 10;
    let counter = Arc::new(AtomicUsize::new(0));

    let mut threads = vec![];

    for worker_id in 1..=workers_count {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..jobs_count {
                counter.fetch_add(1, Ordering::Relaxed);
            }
            println!("Worker {worker_id} completed {jobs_count} jobs");
        });

        threads.push(handle);
    }

    for handle in threads {
        handle.join().unwrap();
    }

    println!();
    println!("Total completed: {}", counter.load(Ordering::Relaxed));
}
