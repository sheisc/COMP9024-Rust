use crate::array2dot::{array_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

const SORT_ALG_NAME: &str = "CountSort";
const IMG_FILE_PREFIX: &str = "images/CountSort";

static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

fn gen_image(arr: &[ArrayElementTy], left: i64, right: i64, index: i64) {
    let seq_no = IMG_COUNT.fetch_add(1, Ordering::Relaxed);
    array_gen_one_image(SORT_ALG_NAME, IMG_FILE_PREFIX, seq_no, arr, left, right, index);
}

pub fn print_array(arr: &[ArrayElementTy]) {
    for x in arr {
        print!("{} ", x);
    }
    println!();
}

/*
    Counting sort (all elements must be non-negative):

    1. find the max value maxVal
    2. count the occurrences of each value v in counters[v], 0 <= v <= maxVal
    3. write the values back in ascending order, each repeated counters[v] times
 */
pub fn count_sort(arr: &mut [ArrayElementTy], _left: i64, _right: i64, n: usize) {
    let mut max_val = arr[0];
    assert!(max_val >= 0);
    for &x in &arr[1..n] {
        assert!(x >= 0);
        if x > max_val {
            max_val = x;
        }
    }

    // init counters
    let mut counters: Vec<ArrayElementTy> = vec![0; (max_val + 1) as usize];

    // counting
    for &val in &arr[..n] {
        counters[val as usize] += 1;
    }

    // save the sorted elements in arr
    let mut k: usize = 0;
    for i in 0..=(max_val as usize) {
        let count = counters[i];
        if count != 0 {
            gen_image(&counters, 0, max_val, i as i64);
        }

        while counters[i] > 0 {
            arr[k] = i as ArrayElementTy;
            k += 1;
            counters[i] -= 1;
        }

        if count != 0 {
            let k = k as i64;
            gen_image(&arr[..k as usize], k - count, k - 1, -1);
        }
    }
}

pub fn test_count_sort() {
    let mut arr: [ArrayElementTy; 9] = [3, 5, 2, 1, 6, 4, 3, 5, 2];
    let len = arr.len();

    gen_image(&arr, -1, -1, -1);

    println!("Before sorting:");
    print_array(&arr);

    count_sort(&mut arr, 0, len as i64 - 1, len);

    gen_image(&arr, -1, -1, -1);

    println!("After sorting:");
    print_array(&arr);
}
