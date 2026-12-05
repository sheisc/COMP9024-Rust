//! The call stack of variadic functions (Rust port of OurPrintf32.c)
//!
//! Stable Rust cannot *define* C-style variadic functions (`fn f(fmt: &str, ...)`).
//! The idiomatic Rust equivalent is to pass the "unnamed parameters" as a slice of
//! tagged values (`&[Arg]`).  The three versions below mirror the C program:
//!
//!   V1: walk the arguments one by one (like va_start()/va_arg()/va_end()).
//!   V2: hand the whole argument list to a "vprintf"-like helper (like passing a va_list).
//!   V3: do the pointer arithmetic ourselves on a simulated 32-bit x86 call-stack area,
//!       where the caller pushed the unnamed parameters contiguously
//!       (int: 4 bytes, double: 8 bytes, no padding), just like cdecl on a 32-bit system.

mod our_printf;

use our_printf::{our_printf32_v3, our_printf_v1, our_printf_v2, Arg};

fn main() {
    let a: i32 = 30;
    let b: i32 = 40;
    let c: i32 = 50;
    let d: f64 = 3.14;
    println!("a = {}, b = {}, c = {}, d = {:.6} ", a, b, c, d);
    let args = [Arg::Int(a), Arg::Int(b), Arg::Int(c), Arg::Double(d)];
    our_printf_v1("a = %d, b = %d, c = %d, d = %f \n", &args);
    our_printf_v2("a = %d, b = %d, c = %d, d = %f \n", &args);
    our_printf32_v3("a = %d, b = %d, c = %d, d = %f \n", &args);
}
