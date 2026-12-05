use crate::array2dot::{array_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

const SORT_ALG_NAME: &str = "MergeSort";
const IMG_FILE_PREFIX: &str = "images/MergeSort";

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
    Merge the two sorted runs arr[left..=middle] and arr[middle+1..=right].
 */
fn do_merge(arr: &mut [ArrayElementTy], tmp: &mut [ArrayElementTy], left: usize, middle: usize, right: usize) {
    let mut i = left;
    let mut j = middle + 1;
    let mut k = left;

    // copy arr[] to tmp[]
    tmp[left..=right].copy_from_slice(&arr[left..=right]);
    // merging
    while i <= middle && j <= right {
        if tmp[i] <= tmp[j] {
            arr[k] = tmp[i];
            i += 1;
        } else {
            arr[k] = tmp[j];
            j += 1;
        }
        k += 1;
    }
    // the rest of the left run
    while i <= middle {
        arr[k] = tmp[i];
        i += 1;
        k += 1;
    }
    // the rest of the right run
    while j <= right {
        arr[k] = tmp[j];
        j += 1;
        k += 1;
    }
}

fn recur_merge_sort(arr: &mut [ArrayElementTy], tmp: &mut [ArrayElementTy], left: usize, right: usize) {
    if left < right {
        let middle = (left + right) / 2;
        recur_merge_sort(arr, tmp, left, middle);

        gen_image(arr, left as i64, middle as i64, -1);

        recur_merge_sort(arr, tmp, middle + 1, right);

        gen_image(arr, (middle + 1) as i64, right as i64, -1);

        // Post-order traversal
        do_merge(arr, tmp, left, middle, right);
    }
}

pub fn merge_sort(arr: &mut [ArrayElementTy], left: i64, right: i64) {
    if left < right {
        let mut tmp: Vec<ArrayElementTy> = vec![0; arr.len()];
        recur_merge_sort(arr, &mut tmp, left as usize, right as usize);

        gen_image(arr, left, right, -1);
    }
}

pub fn test_merge_sort() {
    let mut arr: [ArrayElementTy; 6] = [30, 50, 20, 10, 60, 40];
    let len = arr.len() as i64;

    gen_image(&arr, -1, -1, -1);

    println!("Before sorting:");
    print_array(&arr);

    merge_sort(&mut arr, 0, len - 1);

    gen_image(&arr, -1, -1, -1);

    println!("After sorting:");
    print_array(&arr);
}
