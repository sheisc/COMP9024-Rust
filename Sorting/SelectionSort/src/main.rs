mod array2dot;
mod selection_sort;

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

    selection_sort::test_selection_sort();
}
