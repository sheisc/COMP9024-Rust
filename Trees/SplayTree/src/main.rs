mod splay_tree;
mod splay_tree2dot;

use std::time::{SystemTime, UNIX_EPOCH};

use splay_tree::*;
use splay_tree2dot::{splay_tree_gen_one_image, system};

const MAX_NUM_OF_RANDOM_KEYS: i64 = 1024 * 1024;

/// A tiny pseudo-random number generator (xorshift64*), standing in for srandom()/random().
struct Random(u64);

impl Random {
    fn new(seed: u64) -> Self {
        Random(seed | 1)
    }
    /// Returns a non-negative random number, like random() in C.
    fn next(&mut self) -> i64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as i64
    }
}

/*
    Randomly generate n integers in {0, 1, 2, ..., n-1} and store them in indexes one by one.
 */
fn gen_random_indexes(rng: &mut Random, indexes: &mut [i64], shuffle: bool) {
    let n = indexes.len();
    assert!(n > 0);
    // Generate a sorted list {0, 1, 2, ..., n-1}
    for (i, x) in indexes.iter_mut().enumerate() {
        *x = i as i64;
    }
    if shuffle {
        let mut count = n;
        // randomly generate an integer x in {0, 1, 2, 3, count-1},
        while count > 0 {
            let x = (rng.next() as usize) % count;
            indexes.swap(x, count - 1);
            count -= 1;
        }
    }
}

fn test_splay_tree(nums: &[i64], img_count: &mut i64, has_output: bool) {
    let mut root = create_splay_tree();
    let mut max = 0;

    for &num in nums {
        splay_tree_insert(&mut root, num);
        max = max.max(splay_tree_get_height(&mut root));
        if has_output {
            splay_tree_print_in_order(&root);
            println!();
            let comment = format!("SplayTreeInsert({})", num);
            splay_tree_gen_one_image(&root, "SplayTree", "images/SplayTree", *img_count, &comment);
            *img_count += 1;
        }
    }

    for &num in nums {
        splay_tree_search(&mut root, num);
        max = max.max(splay_tree_get_height(&mut root));
        if has_output {
            splay_tree_print_in_order(&root);
            println!();
            let comment = format!("SplayTreeSearch({})", num);
            splay_tree_gen_one_image(&root, "SplayTree", "images/SplayTree", *img_count, &comment);
            *img_count += 1;
        }
    }

    for &num in nums {
        splay_tree_delete(&mut root, num);
        max = max.max(splay_tree_get_height(&mut root));
        if has_output {
            splay_tree_print_in_order(&root);
            println!();
            let comment = format!("After SplayTreeDelete({})", num);
            splay_tree_gen_one_image(&root, "SplayTree", "images/SplayTree", *img_count, &comment);
            *img_count += 1;
        }
    }
    // | $2^{26}$ | 81|
    println!("| $2^{{{}}}$ | {} |", (nums.len() as f64).log2() as i64, max);
}

fn main() {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(1);
    let mut rng = Random::new(seed);
    let mut img_count = 0;

    system("mkdir -p diagrams");
    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");
    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    let nums = [50, 20, 10, 30, 40, 70, 60, 100, 90, 80];
    test_splay_tree(&nums, &mut img_count, true);

    // random inputs
    let mut n: i64 = 16;
    while n <= MAX_NUM_OF_RANDOM_KEYS {
        let mut indexes = vec![0i64; n as usize];
        gen_random_indexes(&mut rng, &mut indexes, true);
        test_splay_tree(&indexes, &mut img_count, false);
        n *= 4;
    }
}
