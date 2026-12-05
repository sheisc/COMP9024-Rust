use std::io::{self, BufRead, Write};
use std::process::Command;

/*
    In C, the shell reads lines with fgets() and runs them with system():

    $ man system

    int system(const char *command);
    The  system()  library  function uses fork() to create a child process
    that executes the shell command specified in command using execl()  as
    follows:
        execl("/bin/sh", "sh", "-c", command, (char *) NULL);
    system() returns after the command has been completed.

    In Rust, std::process::Command does the fork()+exec(), and .status() waits
    for the child (like waitpid()). We run "/bin/sh -c <line>", exactly as system() does.
 */

const MAX_LINE_LENGTH: usize = 1024;

/// Equivalent of system(): fork + exec "/bin/sh -c command" + wait.
fn system(command: &str) {
    let _ = io::stdout().flush();
    let _ = Command::new("/bin/sh").arg("-c").arg(command).status();
}

fn main() {
    println!("#############################   Simple Shell  ############################");
    println!("Press ctrl+c to exit.\n");
    // print prompt
    print!("% ");
    let _ = io::stdout().flush();
    let stdin = io::stdin();
    let mut command_buf = String::with_capacity(MAX_LINE_LENGTH);
    loop {
        command_buf.clear();
        match stdin.lock().read_line(&mut command_buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // remove the trailing newline
        if command_buf.ends_with('\n') {
            command_buf.pop();
        }
        system(&command_buf);
        print!("% ");
        let _ = io::stdout().flush();
    }
}
