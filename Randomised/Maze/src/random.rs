//! A tiny pseudo-random number generator (xorshift64*), replacing srandom()/random()
//! from the C library, since we do not use external crates.
//!
//! Like the C version (srandom(time(NULL))), it is seeded with the current time,
//! so the output differs from run to run; the actual sequences differ from glibc's random().

use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

thread_local! {
    static STATE: Cell<u64> = const { Cell::new(0x9E37_79B9_7F4A_7C15) };
}

/// Similar with srandom(seed)
pub fn srandom(seed: u64) {
    // avoid the all-zero state, which xorshift can never leave
    let s = seed ^ 0x9E37_79B9_7F4A_7C15;
    STATE.with(|st| st.set(if s == 0 { 1 } else { s }));
}

/// Similar with srandom(time(NULL))
pub fn srandom_time() {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    srandom(secs);
}

/// Similar with random(): returns a non-negative pseudo-random number in [0, 2^31 - 1]
#[allow(dead_code)] // used by explore_maze_randomly() once Q1-Q5 are completed
pub fn random() -> i64 {
    STATE.with(|st| {
        let mut x = st.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        st.set(x);
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as i64
    })
}
