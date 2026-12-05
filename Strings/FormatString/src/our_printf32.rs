use std::fmt;
use std::io::{self, Write};

/// One unnamed argument of a "variadic" call.
#[derive(Clone, Copy, Debug)]
pub enum Arg {
    Int(i32),
    Double(f64),
}

/// A tiny va_list: an iterator over the unnamed arguments.
struct VaList<'a> {
    args: std::slice::Iter<'a, Arg>,
}

impl<'a> VaList<'a> {
    // similar with va_start(ap, fmt)
    fn start(args: &'a [Arg]) -> Self {
        VaList { args: args.iter() }
    }
    // similar with va_arg(ap, int)
    fn arg_int(&mut self) -> i32 {
        match self.args.next() {
            Some(Arg::Int(v)) => *v,
            other => panic!("va_arg(ap, int): got {:?}", other),
        }
    }
    // similar with va_arg(ap, double)
    fn arg_double(&mut self) -> f64 {
        match self.args.next() {
            Some(Arg::Double(v)) => *v,
            other => panic!("va_arg(ap, double): got {:?}", other),
        }
    }
}

/*
    Use va_start() and va_arg() to access the unnamed parameters of a variadic function in C.

    int printf(const char *format, ...);

    Here, the "unnamed parameters" are passed as a slice and accessed via VaList.
 */
pub fn our_printf_v1(fmt: &str, args: &[Arg]) {
    let mut ap = VaList::start(args);
    let mut out = io::stdout();
    print!("OurPrintf_V1(): ");
    let fmt = fmt.as_bytes();
    let mut k = 0;
    while k < fmt.len() {
        if fmt[k] == b'%' {
            // %: This is the leading sign that denotes the beginning of the format specifier
            k += 1;
            match fmt.get(k) {
                Some(b'd') => {
                    let val = ap.arg_int();
                    print!("{}", val);
                    // flush the buffered data, for debugging
                    let _ = out.flush();
                    k += 1;
                }
                Some(b'f') => {
                    let val = ap.arg_double();
                    print!("{:.6}", val);
                    let _ = out.flush();
                    k += 1;
                }
                _ => {
                    // ...
                }
            }
        } else {
            // regular character
            print!("{}", fmt[k] as char);
            let _ = out.flush();
            k += 1;
        }
    }
    // va_end(ap): ap is dropped here
}

/*
    Pass a va_list to vprintf()

        int vprintf(const char *format, va_list ap);

    The Rust counterpart of a va_list is fmt::Arguments (built by format_args!),
    which can be forwarded to the formatting machinery (print!/write!).
 */
pub fn our_printf_v2(args: fmt::Arguments) {
    print!("OurPrintf_V2(): ");
    print!("{}", args);
}

/*
    The call stack of OurPrintf32_V3(fmt, a, b, c, d) on a 32-bit x86 system (cdecl):
    arguments are pushed from right to left, so in memory (low -> high address)
    we have:  fmt (4-byte pointer), a (int), b (int), c (int), d (double).

    We build this layout explicitly (packed, no padding, like the i386 stack).
 */
#[repr(C, packed)]
struct CallStack32 {
    fmt: u32, // a 32-bit char * (we only need its size here)
    a: i32,
    b: i32,
    c: i32,
    d: f64,
}

/*
    In our_printf32_v3(), we do the pointer arithmetic by ourselves on a (simulated) 32-bit stack.
    It is not portable.
    But it can help us get a big picture of what is going on under the hood.
 */
pub fn our_printf32_v3(fmt: &str, a: i32, b: i32, c: i32, d: f64) {
    let stack = CallStack32 { fmt: 0, a, b, c, d };
    // similar with but not necessarily equal to 'va_list ap';
    // ap = ((char *) &fmt) + sizeof(char *);      // similar with va_start(ap, fmt);
    let mut ap: *const u8 = std::ptr::addr_of!(stack.fmt) as *const u8;
    // SAFETY: stays within `stack` (offset 4 of a 24-byte struct).
    ap = unsafe { ap.add(std::mem::size_of::<u32>()) };
    print!("OurPrintf_V3(): ");
    let mut out = io::stdout();
    // Now ap points to the unnamed parameters.
    let fmt = fmt.as_bytes();
    let mut k = 0;
    while k < fmt.len() {
        if fmt[k] == b'%' {
            // %: This is the leading sign that denotes the beginning of the format specifier
            k += 1;
            match fmt.get(k) {
                Some(b'd') => {
                    // SAFETY: the format string matches the layout of CallStack32,
                    // so ap points to an i32 inside `stack` (unaligned reads are required: packed).
                    let ival = unsafe { (ap as *const i32).read_unaligned() }; // similar with va_arg(ap, int)
                    ap = ap.wrapping_add(std::mem::size_of::<i32>());
                    print!("{}", ival);
                    // flush the buffered data, for debugging
                    let _ = out.flush();
                    k += 1;
                }
                Some(b'f') => {
                    // SAFETY: as above, ap points to the f64 inside `stack`.
                    let fval = unsafe { (ap as *const f64).read_unaligned() }; // similar with va_arg(ap, double)
                    ap = ap.wrapping_add(std::mem::size_of::<f64>());
                    print!("{:.6}", fval);
                    let _ = out.flush();
                    k += 1;
                }
                _ => {
                    // ...
                }
            }
        } else {
            // regular character
            print!("{}", fmt[k] as char);
            let _ = out.flush();
            k += 1;
        }
    }
    let _ = ap; // similar with va_end(ap)  (ap = NULL)
}
