// Print an error message to stderr and terminate the program (like Error() in error.c).
macro_rules! error {
    ($($arg:tt)*) => {{
        eprintln!($($arg)*);
        std::process::exit(-1)
    }};
}
pub(crate) use error;
