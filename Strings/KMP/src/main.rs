mod array2dot;
mod kmp;

use kmp::Kmp;
use std::process::Command;

fn main() {
    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = std::fs::create_dir_all("images");
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh").arg("-c").arg("rm -f images/*.dot images/*.png").status();

    let mut kmp = Kmp::new();

    let text = "acaadaaaababaaba";
    let pattern = "aaba";
    kmp.kmp_search(pattern, text);

    kmp.kmp_search("aaa", "aaaabaaaa");

    kmp.kmp_search("aabaabaab", "aaaabaaaabaabaabaa");

    kmp.kmp_search("caba", "ddcabacc");
}
