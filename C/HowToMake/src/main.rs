// User-defined modules (the counterparts of myadd.h/myadd.c and mysub.h/mysub.c)
mod myadd;
mod mysub;

use myadd::add;
use mysub::sub;

fn main() {
    let a: i32 = 9000;
    let b: i32 = 24;
    println!("Hello COMP9024");
    println!("add({}, {}) = {}", a, b, add(a, b));
    println!("sub({}, {}) = {}", a, b, sub(a, b));
}
