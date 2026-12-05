mod hash_set;

use hash_set::HashSet;
use std::process::Command;

// keys
static WORDS: [&str; 12] = [
    "ear", "apply", "ape", "apes", "earth",
    "east", "app", "ace", "early", "earl",
    "aces", "apple",
];

fn main() {
    let mut count: i64 = 0;
    let mut set = HashSet::new();

    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = std::fs::create_dir_all("images");
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh").arg("-c").arg("rm -f images/*.dot images/*.png").status();

    for w in WORDS.iter() {
        set.insert(w);
        set.gen_one_image("OurHashSet", "images/OurHashSet", count);
        count += 1;
    }

    let key = "earl";

    if set.contains(key) {
        println!("\tThe HashSet contains \"{}\"", key);
    }

    set.delete(key);
    set.gen_one_image("OurHashSet", "images/OurHashSet", count);

    println!("After HashSetDelete(pSet, key)");
    if !set.contains(key) {
        println!("\tHashSet doesn't contain \"{}\"", key);
    }
}
