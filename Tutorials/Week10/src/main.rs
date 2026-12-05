mod maze;
mod stack;

use maze::{srandom, Maze};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

// Run a shell command, like system() in C
fn system(cmd: &str) {
    let _ = Command::new("sh").arg("-c").arg(cmd).status();
}

fn main() {
    srandom(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));

    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");

    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    let mut maze = Maze::new();
    maze.explore_maze();

    println!(
        "After completing the code in Q1-Q5 (maze.rs), please also uncomment line {} in {}:\n",
        line!() + 3,
        file!()
    );
    //maze.explore_maze_randomly();
}
