mod maze;
mod random;
mod stack;

use std::process::Command;

fn main() {
    random::srandom_time();

    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = Command::new("sh").arg("-c").arg("mkdir -p images").status();

    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh")
        .arg("-c")
        .arg("rm -f images/*.dot images/*.png")
        .status();

    let mut maze = maze::Maze::new();
    maze.explore_maze();

    print!(
        "After completing the code in Q1-Q5 (maze.rs), please also uncomment line {} in {}:\n\n",
        line!() + 1,
        file!()
    );
    //maze.explore_maze_randomly();
}
