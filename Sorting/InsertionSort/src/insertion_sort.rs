use crate::array2dot::{array_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

const SORT_ALG_NAME: &str = "InsertionSort";
const IMG_FILE_PREFIX: &str = "images/InsertionSort";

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
    Insertion sort: arr[0..i] is already sorted; insert arr[i] into it by shifting
    the larger elements one position to the right.
 */
pub fn insertion_sort(arr: &mut [ArrayElementTy]) {
    let n = arr.len();
    for i in 1..n {
        let cur_value = arr[i];
        let mut ins_pos = i;
        gen_image(arr, 0, i as i64, i as i64);
        let mut j = i;
        while j > 0 && arr[j - 1] > cur_value {
            arr[j] = arr[j - 1];
            ins_pos = j - 1;
            j -= 1;
        }
        arr[ins_pos] = cur_value;
        gen_image(arr, 0, i as i64, ins_pos as i64);
    }
}

pub fn test_insertion_sort() {
    let mut arr: [ArrayElementTy; 6] = [30, 50, 20, 10, 60, 40];

    gen_image(&arr, -1, -1, -1);

    println!("Before sorting:");
    print_array(&arr);

    insertion_sort(&mut arr);

    gen_image(&arr, -1, -1, -1);

    println!("After sorting:");
    print_array(&arr);
}
