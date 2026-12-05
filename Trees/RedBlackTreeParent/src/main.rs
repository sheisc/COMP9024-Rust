mod rb_tree2dot;
mod red_black_tree;

use std::time::{SystemTime, UNIX_EPOCH};

use rb_tree2dot::{rb_tree_gen_one_image, system};
use red_black_tree::{get_left_rotation_count, get_right_rotation_count, RBTree};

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

fn test_rb_tree(nums: &[i64], img_count: &mut i64, check_rb_tree: bool, has_output: bool) {
    let mut tree = RBTree::new();

    for &num in nums {
        tree.insert(num);
        if check_rb_tree {
            assert!(tree.is_rb_tree());
        }
        if has_output {
            tree.print_in_order();
            rb_tree_gen_one_image(&tree, "RBTree", "images/RBTree", *img_count);
            *img_count += 1;
        }
    }
    for &num in nums {
        tree.delete(num);
        if check_rb_tree {
            assert!(tree.is_rb_tree());
        }
        if has_output {
            tree.print_in_order();
            rb_tree_gen_one_image(&tree, "RBTree", "images/RBTree", *img_count);
            *img_count += 1;
        }
    }
}

#[allow(dead_code)]
fn print_arr(arr: &[i64]) {
    for x in arr {
        print!("{},", x);
    }
    println!();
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
    test_rb_tree(&nums, &mut img_count, true, true);

    // random inputs
    let n = 100000;
    let mut indexes = vec![0i64; n];
    gen_random_indexes(&mut rng, &mut indexes, true);
    //print_arr(&indexes);
    test_rb_tree(&indexes, &mut img_count, false, false);

    // statistics
    println!("GetLeftRotationCount(): {}", get_left_rotation_count());
    println!("GetRightRotationCount(): {}", get_right_rotation_count());
}
