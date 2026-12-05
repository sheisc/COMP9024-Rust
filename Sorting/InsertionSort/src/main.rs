mod array2dot;
mod insertion_sort;

use std::process::Command;

// Execute a shell command, like system() in C
fn system(cmd: &str) {
    let _ = Command::new("sh").arg("-c").arg(cmd).status();
}

fn main() {
    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");
    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    insertion_sort::test_insertion_sort();
}
