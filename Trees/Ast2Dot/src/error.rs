/// Report an error on stderr and terminate the program (like exit(-1) in C).
pub fn error(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(-1);
}
