mod int2str;
mod stack;

use int2str::print_integer;
use stack::StackItem;
use std::process::Command;

fn main() {
    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = Command::new("sh").arg("-c").arg("mkdir -p images").status();
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh")
        .arg("-c")
        .arg("rm -f images/*.dot images/*.png")
        .status();

    let x: StackItem = 20249024;

    print_integer(x, 10);
    print_integer(x, 16);
    //print_integer(x, 8);
    //print_integer(x, 2);
}
