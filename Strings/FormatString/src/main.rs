/*******************************************************************
                Format String (C-style variadic functions, in Rust)

    1.  How does a variadic function in C work
        (see our_printf32_v3() in our_printf32.rs)

    2.  The call stack memory layout when calling a variadic function on a 32-bit system

    3.  How to use va_start() and va_arg() to access the unnamed parameters of a variadic function
        (see our_printf_v1() in our_printf32.rs)

    Stable Rust cannot *define* C variadic functions, so the unnamed
    parameters are modelled as a slice of `Arg` (V1), as `fmt::Arguments`
    (V2), and as a hand-built 32-bit x86 call-stack image (V3).

                                             COMP9024

 *******************************************************************/
mod our_printf32;

use our_printf32::{our_printf32_v3, our_printf_v1, our_printf_v2, Arg};

fn main() {
    let a: i32 = 30;
    let b: i32 = 40;
    let c: i32 = 50;
    let d: f64 = 3.14;
    print!("a = {}, b = {}, c = {}, d = {:.6} \n", a, b, c, d);
    our_printf_v1(
        "a = %d, b = %d, c = %d, d = %f \n",
        &[Arg::Int(a), Arg::Int(b), Arg::Int(c), Arg::Double(d)],
    );
    our_printf_v2(format_args!("a = {}, b = {}, c = {}, d = {:.6} \n", a, b, c, d));
    our_printf32_v3("a = %d, b = %d, c = %d, d = %f \n", a, b, c, d);
}
