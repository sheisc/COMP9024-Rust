use crate::array2dot::{array_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

fn gen_image(arr: &[ArrayElementTy], left: i64, right: i64, index: i64) {
    let seq_no = IMG_COUNT.fetch_add(1, Ordering::Relaxed);
    array_gen_one_image("SelectionSort", "images/SelectionSort", seq_no, arr, left, right, index);
}

pub fn print_array(arr: &[ArrayElementTy]) {
    for x in arr {
        print!("{} ", x);
    }
    println!();
}

/*
    Selection sort: in pass i, select the minimum of arr[i], arr[i+1], ..., arr[n-1]
    and swap it into arr[i].
 */
pub fn selection_sort(arr: &mut [ArrayElementTy], _left: i64, _right: i64) {
    let n = arr.len() as i64;
    let mut i = 0;
    while i <= n - 2 {
        // Elements: arr[i], arr[i+1], ...,  arr[n-1]
        let mut min_index = i;
        gen_image(arr, i, n - 1, i);
        for j in (i + 1)..=(n - 1) {
            if arr[j as usize] < arr[min_index as usize] {
                min_index = j;
            }
        }

        gen_image(arr, i, n - 1, min_index);
        arr.swap(i as usize, min_index as usize);
        gen_image(arr, i, n - 1, i);
        i += 1;
    }
}

pub fn test_selection_sort() {
    let mut arr: [ArrayElementTy; 6] = [30, 50, 20, 10, 60, 40];
    let len = arr.len() as i64;

    gen_image(&arr, -1, -1, -1);

    println!("Before sorting:");
    print_array(&arr);

    selection_sort(&mut arr, 0, len - 1);

    gen_image(&arr, -1, -1, -1);

    println!("After sorting:");
    print_array(&arr);
}
