mod btree;
mod btree2dot;
mod queue;
mod rb_tree2dot;
mod red_black_tree;

use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use btree::rb_tree_to_234_tree;
use btree2dot::btree_gen_one_image;
use rb_tree2dot::{rb_tree_gen_one_image, system};
use red_black_tree::{RBTree, RBTreeNode};

const MAX_NUM_OF_RANDOM_KEYS: i64 = 1024 * 1024 * 16;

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

fn print_node_info(node: &RBTreeNode) {
    print!("{} ", node.value.num_val);
    // For debugging
    let _ = std::io::stdout().flush();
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

fn test_rb_tree(nums: &[i64], cnt: &mut i64, check_rb_tree: bool, has_output: bool) {
    // Create an empty binary tree
    let mut tree = RBTree::new();
    let mut err_cnt = 0;
    let mut btree_cnt = 0;
    let n = nums.len();

    tree.set_intermediate_images(has_output);

    // *******************************  Testing insert() *******************************
    for &num in nums {
        if has_output {
            *cnt += 1;
            rb_tree_gen_one_image(&tree, "RBTree", "images/RBTree1Insert", *cnt, "Before RBTreeInsert()", num);
        }
        tree.insert(num, cnt);
        if check_rb_tree && !tree.is_rb_tree() {
            err_cnt += 1;
        }
        if has_output {
            tree.in_order_traversal(tree.root, &mut print_node_info);
            println!();
            *cnt += 1;
            rb_tree_gen_one_image(&tree, "RBTree", "images/RBTree1Insert", *cnt, "After RBTreeInsert()", num);
            // convert the red-black tree to a 2-3-4 tree.
            let b = rb_tree_to_234_tree(&tree, tree.root);
            btree_cnt += 1;
            btree_gen_one_image(b.as_deref(), "RBTree", "images/RBTree3BTree", btree_cnt);
        }
    }

    let root = tree.root;
    let bh = tree.black_height(root);
    println!("| $2^{{{}}}$ | {} | {} |", (n as f64).log2() as i64, bh, tree.real_height(root));

    assert_eq!(err_cnt, 0);

    // *******************************  Testing delete() *******************************
    for &num in nums {
        if has_output {
            *cnt += 1;
            rb_tree_gen_one_image(&tree, "RBTree", "images/RBTree2Delete", *cnt, "Before RBTreeDelete()", num);
        }
        tree.delete(num, cnt);
        if check_rb_tree && !tree.is_rb_tree() {
            err_cnt += 1;
        }
        if has_output {
            tree.in_order_traversal(tree.root, &mut print_node_info);
            println!();
            *cnt += 1;
            rb_tree_gen_one_image(&tree, "RBTree", "images/RBTree2Delete", *cnt, "After RBTreeDelete()", num);
        }
    }

    assert_eq!(err_cnt, 0);
    // The tree is released when it goes out of scope.
}

fn main() {
    let mut cnt: i64 = 0;
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(1);
    let mut rng = Random::new(seed);

    system("mkdir -p diagrams");
    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");
    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    let nums = [50, 20, 10, 30, 40, 70, 60, 100, 90, 80];
    test_rb_tree(&nums, &mut cnt, true, true);

    // random inputs
    let mut n: i64 = 16;
    while n <= MAX_NUM_OF_RANDOM_KEYS {
        let mut indexes = vec![0i64; n as usize];
        gen_random_indexes(&mut rng, &mut indexes, true);
        test_rb_tree(&indexes, &mut cnt, false, false);
        n *= 4;
    }
}
