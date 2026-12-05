/********************************************************************************
    Multi-threaded counter WITHOUT a mutex lock.

    In C, 'counter = counter + 1;' is a non-atomic read-modify-write
    (load, add, store), so concurrent threads lose updates and the final value
    is usually less than N_THREADS * N_LOOPS.

    Safe Rust forbids data races, so we model the same race explicitly:
    an atomic *load* followed by a separate atomic *store* (not fetch_add()).
    Another thread may update the counter between our load and store,
    and its update is then overwritten (lost).

                                                            COMP9024
 ***********************************************************************************/

use std::sync::atomic::{AtomicI64, Ordering};
use std::thread;

const N_LOOPS: i64 = 1000 * 1000;

const N_THREADS: usize = 8;

// ticket counter
static COUNTER: AtomicI64 = AtomicI64::new(0);

/*
    Increase the counter.
 */
fn run() {
    for _ in 0..N_LOOPS {
        // counter = counter + 1;   (load, add, store: NOT atomic as a whole)
        let v = COUNTER.load(Ordering::Relaxed);
        COUNTER.store(v + 1, Ordering::Relaxed);
    }
}

fn main() {
    let workers: Vec<_> = (0..N_THREADS).map(|_| thread::spawn(run)).collect();
    // The main thread waits until all sub-threads have finished.
    for w in workers {
        w.join().unwrap();
    }
    //
    println!("counter == {}", COUNTER.load(Ordering::Relaxed));
}
