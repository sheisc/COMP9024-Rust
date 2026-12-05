mod trie;

use std::process::Command;
use trie::create_trie;

static WORDS: [&str; 11] = [
    "ear", "apply", "ape", "apes", "earth",
    "east", "app", "ace", "early", "earl",
    "aces",
];

// The meaning of each word
static MEANINGS: [&str; 11] = [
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
];

fn test_dictionary(img_count: &mut i64) {
    let mut t = create_trie();

    for (w, m) in WORDS.iter().zip(MEANINGS.iter()) {
        t.insert(w, m);
        t.gen_one_image("TrieInsert", "images/TrieInsert", *img_count);
        *img_count += 1;
    }

    println!("Our dictionary contains the following items:\n");
    for w in WORDS.iter() {
        if let Some(value) = t.search_key(w) {
            println!("{}\n\t{}", w, value);
        }
    }
    println!();

    let new_word = "nullpointer";
    match t.search_key(new_word) {
        None => println!("Our dictionary does not contain the word \"{}\"\n", new_word),
        Some(value) => println!("{}\n\t{}", new_word, value),
    }
}

/*
    IP Address Lookup Using Trie

    ------------------------------------------------------
        IP Address (binary)        Action
    ------------------------------------------------------
        1xxxxxxx                   Block
        0xxxxxxx                   Forward
        1111xxxx                   Block and alarm
        000xxxxx                   Forward and alarm
    ------------------------------------------------------
 */

static IP_PREFIX: [&str; 4] = ["1", "0", "1111", "000"];

static ACTIONS: [&str; 4] = ["Block", "Forward", "Block and alarm", "Forward and alarm"];

fn test_longest_prefix_match(img_count: &mut i64) {
    let mut t = create_trie();
    for (p, a) in IP_PREFIX.iter().zip(ACTIONS.iter()) {
        t.insert(p, a);
        t.gen_one_image("TrieInsert", "images/TrieInsert", *img_count);
        *img_count += 1;
    }
    // To be simple, only 8 bits are used here, rather than 32 bits in IPv4
    let ip_addrs = ["10000011", "00111111", "11110100", "11111000", "00011111"];
    for ip in ip_addrs.iter() {
        match t.longest_prefix_match(ip) {
            Some(value) => println!("{} ---> {}", ip, value),
            None => println!("{} ---> NO Action Specified", ip),
        }
    }
}

fn main() {
    // (a static variable in the C version)
    let mut img_count: i64 = 1;

    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = std::fs::create_dir_all("images");
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh").arg("-c").arg("rm -f images/*.dot images/*.png").status();

    test_dictionary(&mut img_count);
    test_longest_prefix_match(&mut img_count);
}
