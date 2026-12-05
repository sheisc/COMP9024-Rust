use crate::array2dot::{array_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

const SORT_ALG_NAME: &str = "BubbleSort";
const IMG_FILE_PREFIX: &str = "images/BubbleSort";

static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

fn gen_image(arr: &[ArrayElementTy], left: i64, right: i64, index: i64) {
    let seq_no = IMG_COUNT.fetch_add(1, Ordering::Relaxed);
    array_gen_one_image(SORT_ALG_NAME, IMG_FILE_PREFIX, seq_no, arr, left, right, index);
}

/*
    fn print_array(arr: &[ArrayElementTy])

        Print the values of the n elements in the slice arr:

            arr[0],  arr[1],    arr[2],    ...,  arr[n-1]
 */
pub fn print_array(arr: &[ArrayElementTy]) {
    for x in arr {
        print!("{} ", x);
    }
    println!();
}

/*
    Bubble sort the n numbers in arr.
    The elements are sorted in an ascending order (from the least to the greatest).
 */
pub fn bubble_sort(arr: &mut [ArrayElementTy]) {
    let n = arr.len() as i64;
    /*
        1. i_max represents the max value of i in a pass
              (in the following "if arr[i] > arr[i+1]")

        2. (n-1) passes needed in Bubble Sort
     */
    let mut i_max = n - 2;
    while i_max >= 0 {
        // (n-1) passes
        // println!() is quite useful in observing the behavior of a program
        println!("............... iMax = {} ...............\n", i_max);
        print_array(&arr[..(i_max + 2) as usize]);
        println!("\n");

        // i is in [0, i_max] in the current pass
        for i in 0..=i_max {
            let iu = i as usize;
            gen_image(arr, 0, i_max + 1, i);

            if arr[iu] > arr[iu + 1] {
                // swap arr[i] and arr[i+1]
                arr.swap(iu, iu + 1);
                println!("After swapping ptr[{}] and ptr[{}]:", i, i + 1);
                print_array(&arr[..(i_max + 2) as usize]);
                println!();

                gen_image(arr, 0, i_max + 1, i);
            }
        }
        i_max -= 1;
    }
}

pub fn test_bubble_sort() {
    let mut arr: [ArrayElementTy; 6] = [30, 50, 20, 10, 60, 40];

    gen_image(&arr, -1, -1, -1);

    println!("Before sorting:");
    print_array(&arr);
    bubble_sort(&mut arr);
    println!("After sorting:");
    print_array(&arr);

    gen_image(&arr, -1, -1, -1);
}
