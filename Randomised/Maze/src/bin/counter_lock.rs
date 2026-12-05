/********************************************************************************
    Multi-threaded counter protected by a mutex lock.

    Each of the N_THREADS threads increases the shared counter N_LOOPS times.
    With the lock, the final value is always N_THREADS * N_LOOPS.

                                                            COMP9024
 ***********************************************************************************/

use std::sync::Mutex;
use std::thread;

const N_LOOPS: i64 = 1000 * 1000;

const N_THREADS: usize = 8;

// mutually exclusive: the ticket counter lives inside the mutex
static COUNTER: Mutex<i64> = Mutex::new(0);

/*
    Increase the counter.
 */
fn run() {
    for _ in 0..N_LOOPS {
        // lock; the lock is released when the guard goes out of scope (unlock)
        let mut counter = COUNTER.lock().unwrap();
        *counter += 1;
    }
}

fn main() {
    let workers: Vec<_> = (0..N_THREADS).map(|_| thread::spawn(run)).collect();
    // The main thread waits until all sub-threads have finished.
    for w in workers {
        w.join().unwrap();
    }
    //
    println!("counter == {}", *COUNTER.lock().unwrap());
}
