mod array2dot;
mod boyer_moore;

use boyer_moore::BoyerMoore;
use std::process::Command;

fn main() {
    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = std::fs::create_dir_all("images");
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh").arg("-c").arg("rm -f images/*.dot images/*.png").status();

    let mut bm = BoyerMoore::new();

    let mut text = "acaadaaaababaaba";
    let mut pattern = "aaba";
    bm.boyer_moore_good_suffix(pattern, text);

    text = "aaaabaaaa";
    pattern = "aaa";
    bm.boyer_moore_good_suffix(pattern, text);

    bm.boyer_moore_good_suffix("aabaabaab", "aaaabaaaabaabaabaa");

    bm.boyer_moore_good_suffix("caba", "ddcabacc");
}
