use std::os::unix::ffi::OsStrExt;

/*
    Suppose we execute "./main aa bb cc dd".

    Memory Layout (as seen by a C program)

    ///////////////// Command Line Arguments ///////////////////////

                 -------------
                     NULL
                  argv[argc-1]    ---------->  "dd"
                    ....
                    argv[1]       ---------->  "aa"
    argv  ------>   argv[0]       ---------->  "./main"
                  -------------
    char **       array of (char *)

    ///////////////// Environment Variables ///////////////////////

                 -------------
                     NULL
                     ...         ---------->  "...=....."
                    env[1]       ---------->  "...=....."
    env  ------>    env[0]       ---------->  "SHELL=/bin/bash"
                  -------------
    char **       array of (char *)

    In Rust, main() takes no parameters. The same information is available
    through std::env::args_os() and std::env::vars_os().
  */

fn main() {
    println!("\n\n*************** COMP9024 TestEnvironment() ***************\n");

    let argv: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let argc = argv.len();

    // print the command-line arguments
    println!();
    println!("argc = {}\n", argc);
    for (i, arg) in argv.iter().enumerate() {
        println!("argv[{}] = {}", i, arg.to_string_lossy());
    }

    // print the command-line arguments in another way (an iterator plays the role of char **pStr)
    println!();
    let mut p_str = argv.iter();
    while let Some(s) = p_str.next() {
        println!("{}", s.to_string_lossy());
    }

    // print all the environment variables (passed to this program by the shell)
    println!("\n");
    for (k, v) in std::env::vars_os() {
        let mut line = k.as_bytes().to_vec();
        line.push(b'=');
        line.extend_from_slice(v.as_bytes());
        println!("{}", String::from_utf8_lossy(&line));
    }

    println!();
    if let (Some(name), Some(shell)) = (std::env::var_os("HOME"), std::env::var_os("SHELL")) {
        println!(
            "Your HOME directory is {}.\nYour SHELL is {}.",
            name.to_string_lossy(),
            shell.to_string_lossy()
        );
    }
}
