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
            for _ in 0..10 {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        });

        threads.push(handle);
        println!("Worker {worker_id} completed {jobs_count} jobs");
    }

    for thread in threads {
        thread.join().unwrap();
    }

    println!();
    println!("Total completed: {}", counter.load(Ordering::SeqCst));
}
