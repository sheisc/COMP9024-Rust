use crate::heap2dot::{heap_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

const SORT_ALG_NAME: &str = "HeapSort";
const IMG_FILE_PREFIX: &str = "images/HeapSort";

static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

fn gen_image(arr: &[ArrayElementTy], n: usize, root: i64) {
    let seq_no = IMG_COUNT.fetch_add(1, Ordering::Relaxed);
    heap_gen_one_image(SORT_ALG_NAME, IMG_FILE_PREFIX, seq_no, arr, n, root);
}

pub fn print_array(arr: &[ArrayElementTy]) {
    for x in arr {
        print!("{} ", x);
    }
    println!();
}

/*
    Heapify a subtree at index i (only the first n elements belong to the heap).
 */
fn heapify(arr: &mut [ArrayElementTy], n: usize, i: usize) {
    let mut max_index = i;

    let left_index = 2 * i + 1;
    let right_index = 2 * i + 2;

    // left child
    if left_index < n && arr[left_index] > arr[max_index] {
        max_index = left_index;
    }

    // right child
    if right_index < n && arr[right_index] > arr[max_index] {
        max_index = right_index;
    }

    if i != max_index {
        // Now the max value is at index i
        arr.swap(i, max_index);
        // Recursively heapify the sub-subtree at max_index
        heapify(arr, n, max_index);
    }
}

pub fn heap_sort(arr: &mut [ArrayElementTy]) {
    let n = arr.len();
    /*
        build a max heap

        (n / 2 - 1) * 2 + 1  = n - 1,  the index of the last element
     */
    for i in (0..n / 2).rev() {
        gen_image(arr, n, i as i64);
        heapify(arr, n, i);
        gen_image(arr, n, i as i64);
    }

    for i in (1..n).rev() {
        // move the max value to the end
        arr.swap(0, i);
        gen_image(arr, i + 1, 0);

        gen_image(arr, i, 0);
        // heapify the tree at index 0, with i elements
        heapify(arr, i, 0);
        gen_image(arr, i, 0);
    }
}

pub fn test_heap_sort() {
    let mut arr: [ArrayElementTy; 6] = [30, 50, 20, 10, 60, 40];
    let len = arr.len();

    gen_image(&arr, len, -1);

    println!("Before sorting:");
    print_array(&arr);

    heap_sort(&mut arr);

    gen_image(&arr, len, -1);

    println!("After sorting:");
    print_array(&arr);
}
