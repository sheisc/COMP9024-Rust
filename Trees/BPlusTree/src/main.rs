mod bplus_tree;
mod bplus_tree_2_dot;

use bplus_tree::{BPlusTree, KEY_VALUE_GAP_FOR_TESTING, USE_KEY_VALUE_GAP_FOR_TESTING};

// At least md-way
const BPLUS_TREE_MINIMUM_DEGREE: i64 = 2;

// Set it to true to run the out-of-order test (ENABLE_OUT_OF_ORDER_TEST in C)
const ENABLE_OUT_OF_ORDER_TEST: bool = false;

const MAX_N: i64 = 100000;

// A tiny pseudo-random number generator (xorshift64*), replacing srandom()/random() in C.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    fn random(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 33) & 0x7fff_ffff
    }
}

/*
    Randomly generate n integers in {0, 1, 2, ..., n-1} and store them in indexes one by one.
 */
fn gen_random_indexes(rng: &mut Rng, indexes: &mut [i64]) {
    let n = indexes.len();
    assert!(n > 0);
    // Generate a sorted list {0, 1, 2, ..., n-1}
    for (i, x) in indexes.iter_mut().enumerate() {
        *x = i as i64;
    }
    let mut count = n;
    // randomly generate an integer x in {0, 1, 2, 3, count-1},
    while count > 0 {
        let x = (rng.random() % count as u64) as usize;
        indexes.swap(x, count - 1);
        count -= 1;
    }
}

fn test_bplus_tree(md: i64, rand_keys1: &[i64], rand_keys2: &[i64]) {
    let mut tree = BPlusTree::new(md);
    let mut max = 0;
    // insert + traverse + range query
    for &k in rand_keys1 {
        if USE_KEY_VALUE_GAP_FOR_TESTING {
            tree.insert(k, k + KEY_VALUE_GAP_FOR_TESTING);
        } else {
            tree.insert(k, k);
        }
        tree.traverse();
        if max < k {
            max = k;
        }
        tree.range_query(0, max);
    }

    // delete + traverse + range query
    for &k in rand_keys2 {
        tree.delete(k);
        tree.traverse();
        tree.range_query(0, max);
    }
}

#[allow(dead_code)]
fn print_arr(arr: &[i64]) {
    for x in arr {
        print!("{}, ", x);
    }
    println!();
}

// create a sub-directory 'images' (if it is not present) in the current directory,
// and remove the *.dot and *.png files in it
fn prepare_dirs() {
    let _ = std::fs::create_dir_all("diagrams");
    let _ = std::fs::create_dir_all("images");
    if let Ok(entries) = std::fs::read_dir("images") {
        for e in entries.flatten() {
            let p = e.path();
            if matches!(p.extension().and_then(|s| s.to_str()), Some("dot") | Some("png")) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

fn main() {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut rng = Rng::new(seed);

    prepare_dirs();

    // Other tests (disabled in the C version, too):
    //   test_bplus_tree(BPLUS_TREE_MINIMUM_DEGREE, &[0, 1, ..., 9], &[0, 1, ..., 9]);
    //   test_bplus_tree(BPLUS_TREE_MINIMUM_DEGREE, &[5, 9, 3, 0, 8, 1, 2, 7, 6, 4], &[1, 5, 6, 7, 3, 0, 2, 9, 8, 4]);

    let arr2: [i64; 10] = [50, 20, 10, 30, 40, 70, 60, 100, 90, 80];
    test_bplus_tree(BPLUS_TREE_MINIMUM_DEGREE, &arr2, &arr2);

    if ENABLE_OUT_OF_ORDER_TEST {
        let mut md = 2;
        while md <= 256 {
            let mut n = 10;
            while n <= MAX_N {
                println!("md = {}, n = {}", md, n);
                let mut rand_keys1 = vec![0i64; n as usize];
                gen_random_indexes(&mut rng, &mut rand_keys1);
                let mut rand_keys2 = vec![0i64; n as usize];
                gen_random_indexes(&mut rng, &mut rand_keys2);
                test_bplus_tree(md, &rand_keys1, &rand_keys2);
                n *= 10;
            }
            md *= 2;
        }
    }
}
