use crate::array2dot::{array_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

fn gen_image(arr: &[ArrayElementTy], left: i64, right: i64, index: i64) {
    let seq_no = IMG_COUNT.fetch_add(1, Ordering::Relaxed);
    array_gen_one_image("QuickSort", "images/QuickSort", seq_no, arr, left, right, index);
}

pub fn print_array(arr: &[ArrayElementTy]) {
    for x in arr {
        print!("{} ", x);
    }
    println!();
}

/*
    Given an array, one element is chosen and others are partitioned
    into two subsets:
    (1) those less than the partition element
    (2) those greater than or equal to it

    The same process is then applied recursively to the two subsets.

    When a subset has fewer than two elements,
    it doesn't need any sorting; this stops the recursion.
 */
pub fn quick_sort(arr: &mut [ArrayElementTy], left: i64, right: i64) {
    if left >= right {
        return;
    }
    let pivot = (left + right) / 2;

    gen_image(arr, left, right, pivot);

    // move partition element to arr[left]
    arr.swap(left as usize, pivot as usize);

    gen_image(arr, left, right, left);

    let mut last = left;

    // partitionElement, [smaller elements],  [elements larger or equal to]
    for i in (left + 1)..=right {
        if arr[i as usize] < arr[left as usize] {
            last += 1;
            arr.swap(last as usize, i as usize);
        }
    }

    gen_image(arr, left, right, left);

    // [smaller elements],  partitionElement, [elements larger or equal to]
    arr.swap(left as usize, last as usize);

    gen_image(arr, left, right, last);
    //
    quick_sort(arr, left, last - 1);
    quick_sort(arr, last + 1, right);
}

pub fn test_quick_sort() {
    let mut arr: [ArrayElementTy; 6] = [30, 50, 20, 10, 60, 40];
    let len = arr.len() as i64;

    gen_image(&arr, -1, -1, -1);

    println!("Before sorting:");
    print_array(&arr);

    quick_sort(&mut arr, 0, len - 1);

    println!("After sorting:");
    print_array(&arr);

    gen_image(&arr, -1, -1, -1);
}
