mod hash_map;

use hash_map::HashMap;
use std::process::Command;

// keys
static WORDS: [&str; 12] = [
    "ear", "apply", "ape", "apes", "earth",
    "east", "app", "ace", "early", "earl",
    "aces", "apple",
];

// values
static MEANINGS: [&str; 12] = [
    "the sense organ for hearing",
    "put into service",
    "a large primate that lacks a tail",
    "the plural noun of the word ape",
    "the planet on which we live",

    "the eastern part of the world",
    "an application, especially as downloaded by a user to a mobile device",
    "a playing card with a single spot on it",
    "happening or done before the usual or expected time",
    "a British nobleman",

    "the plural noun of the word ace",
    "a round fruit with firm, white flesh and a green, red, or yellow skin",
];

fn main() {
    let mut count: i64 = 0;
    let mut map = HashMap::new();

    let n = WORDS.len();
    assert_eq!(n, MEANINGS.len());

    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = std::fs::create_dir_all("images");
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh").arg("-c").arg("rm -f images/*.dot images/*.png").status();

    for i in 0..n {
        map.put(WORDS[i], MEANINGS[i]);
        map.gen_one_image("OurHashMap", "images/OurHashMap", count);
        count += 1;
    }

    // Demonstrate get and put
    let mut key = WORDS[0];
    let value = map.get(key).map(str::to_string);
    if let Some(v) = &value {
        println!("\nThe meaning of \"{}\": {}", key, v);
    }

    print!("\nUpdating the meaning of \"{}\"", key);
    if value.is_some() {
        map.put(key, "The sense organ for hearing");
    }

    if let Some(v) = map.get(key) {
        println!("\nThe meaning of \"{}\": {}", key, v);
    }

    key = "earl";
    println!("\nHashMapDelete(pMap, \"{}\")", key);
    map.delete(key);

    map.gen_one_image("OurHashMap", "images/OurHashMap", count);

    if map.get(key).is_none() {
        println!("\nThe hash map does not contain the key \"{}\"\n", key);
    }

    for w in WORDS.iter() {
        match map.get(w) {
            None => println!("\t \"{}\" not found", w),
            Some(v) => println!("\t {}: {}", w, v),
        }
    }
}
