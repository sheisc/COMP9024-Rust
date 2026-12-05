use std::io::{self, Write};

/// One "unnamed parameter" of our variadic printf.
/// (In C, the callee has no idea of the types; the format string tells it.
///  In Rust, we carry the type along with the value.)
#[derive(Clone, Copy, Debug)]
pub enum Arg {
    Int(i32),
    Double(f64),
}

/// A tiny cursor over the argument list, playing the role of `va_list ap`.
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
            other => panic!("va_arg(ap, int): unexpected argument {:?}", other),
        }
    }
    // similar with va_arg(ap, double)
    fn arg_double(&mut self) -> f64 {
        match self.args.next() {
            Some(Arg::Double(v)) => *v,
            other => panic!("va_arg(ap, double): unexpected argument {:?}", other),
        }
    }
}

/// Use va_start()/va_arg()-like operations to access the unnamed parameters.
///
///     int printf(const char *format, ...);
pub fn our_printf_v1(fmt: &str, args: &[Arg]) {
    let mut ap = VaList::start(args);
    print!("OurPrintf_V1(): ");
    let mut chars = fmt.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            // %: This is the leading sign that denotes the beginning of the format specifier
            match chars.peek() {
                Some('d') => {
                    chars.next();
                    let val = ap.arg_int();
                    print!("{}", val);
                    // flush the buffered data, for debugging
                    io::stdout().flush().ok();
                }
                Some('f') => {
                    chars.next();
                    let val = ap.arg_double();
                    print!("{:.6}", val);
                    io::stdout().flush().ok();
                }
                _ => {
                    // ...
                }
            }
        } else {
            // regular character
            print!("{}", ch);
            io::stdout().flush().ok();
        }
    }
    // va_end(ap): `ap` is dropped here
}

/// A minimal vprintf(): formats `fmt` using an already-started argument list.
fn vprintf(fmt: &str, ap: &mut VaList) {
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            match chars.next() {
                Some('d') => out.push_str(&ap.arg_int().to_string()),
                Some('f') => out.push_str(&format!("{:.6}", ap.arg_double())),
                Some('%') => out.push('%'),
                Some(other) => {
                    out.push('%');
                    out.push(other);
                }
                None => out.push('%'),
            }
        } else {
            out.push(ch);
        }
    }
    print!("{}", out);
}

/// Pass a va_list to vprintf()
///
///     int vprintf(const char *format, va_list ap);
pub fn our_printf_v2(fmt: &str, args: &[Arg]) {
    let mut ap = VaList::start(args);
    print!("OurPrintf_V2(): ");
    vprintf(fmt, &mut ap);
}

/// In OurPrintf32_V3(), we do the pointer arithmetic by ourselves.
///
/// On a 32-bit x86 system, the caller pushes the unnamed parameters onto the call stack,
/// right after (at higher addresses than) the named parameter `fmt`:
///
///         |  d (double, 8 bytes) |
///         |  c (int, 4 bytes)    |
///         |  b (int, 4 bytes)    |
///         |  a (int, 4 bytes)    |   <---- ap = ((char *) &fmt) + sizeof(char *)
///         |  fmt (char *)        |
///         |  return address      |
///
/// Rust does not let us peek at our caller's frame, so we build that memory area
/// ourselves (a byte buffer with the same layout) and then walk it with a raw pointer.
/// It is not portable, but it shows what is going on under the hood.
pub fn our_printf32_v3(fmt: &str, args: &[Arg]) {
    // "The caller" lays out the parameters contiguously, like a 32-bit call stack.
    let mut frame: Vec<u8> = Vec::new();
    for arg in args {
        match arg {
            Arg::Int(v) => frame.extend_from_slice(&v.to_ne_bytes()),
            Arg::Double(v) => frame.extend_from_slice(&v.to_ne_bytes()),
        }
    }
    let end = frame.as_ptr_range().end;

    // similar with but not necessarily equal to 'va_list ap'; ... va_start(ap, fmt);
    let mut ap: *const u8 = frame.as_ptr();
    print!("OurPrintf_V3(): ");
    let bytes = fmt.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            // %: This is the leading sign that denotes the beginning of the format specifier
            i += 1;
            if i < bytes.len() && bytes[i] == b'd' {
                assert!(ap.wrapping_add(4) <= end);
                // SAFETY: ap stays within `frame` (checked above); read_unaligned since the
                // simulated 32-bit stack has no alignment padding.
                let ival = unsafe { (ap as *const i32).read_unaligned() }; // similar with va_arg(ap, int)
                ap = ap.wrapping_add(std::mem::size_of::<i32>());
                print!("{}", ival);
                // flush the buffered data, for debugging
                io::stdout().flush().ok();
                i += 1;
            } else if i < bytes.len() && bytes[i] == b'f' {
                assert!(ap.wrapping_add(8) <= end);
                // SAFETY: as above.
                let fval = unsafe { (ap as *const f64).read_unaligned() }; // similar with va_arg(ap, double)
                ap = ap.wrapping_add(std::mem::size_of::<f64>());
                print!("{:.6}", fval);
                io::stdout().flush().ok();
                i += 1;
            } else {
                // ...
            }
        } else {
            // regular character (fmt is printed byte by byte, like printf("%c", *fmt))
            io::stdout().write_all(&bytes[i..i + 1]).ok();
            io::stdout().flush().ok();
            i += 1;
        }
    }
    // similar with va_end(ap)
    let _ = ap;
}
