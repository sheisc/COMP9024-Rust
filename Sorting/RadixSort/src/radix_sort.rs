use crate::array2dot::{array_gen_one_image, ArrayElementTy};
use std::sync::atomic::{AtomicI64, Ordering};

const SORT_ALG_NAME: &str = "RadixSort";
const IMG_FILE_PREFIX: &str = "images/RadixSort";

// DEFAULT_RADIX can be 2, 8, 10, ...
pub const DEFAULT_RADIX: usize = 10;

static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

pub struct DigitBucket {
    // for storing n elements at most, where n is specified in RadixInfo
    pub elements: Vec<ArrayElementTy>,
    // the actual number of elements stored
    pub count: usize,
}

pub struct RadixInfo {
    pub arr: Vec<DigitBucket>,
    // for sorting n elements
    #[allow(dead_code)]
    pub n: usize,
}

impl RadixInfo {
    pub fn new(n: usize) -> Self {
        let arr = (0..DEFAULT_RADIX)
            .map(|_| DigitBucket { elements: vec![0; n], count: 0 })
            .collect();
        RadixInfo { arr, n }
    }
}
// The memory is released automatically when a RadixInfo is dropped (ReleaseRadixInfo() in C).

pub fn print_array(arr: &[ArrayElementTy]) {
    let n = arr.len();
    for (i, x) in arr.iter().enumerate() {
        print!("{}", x);
        if i + 1 < n {
            print!(", ");
        } else {
            print!(" ");
        }
    }
    println!();
}

fn get_max_value(arr: &[ArrayElementTy]) -> ArrayElementTy {
    let mut max_val = arr[0];
    for &x in arr {
        assert!(x >= 0);
        if x > max_val {
            max_val = x;
        }
    }
    max_val
}

/*
    LSD radix sort: distribute the elements into buckets by one digit at a time
    (from the least significant digit), then collect them back in bucket order.
 */
pub fn radix_sort(arr: &mut [ArrayElementTy]) {
    let n = arr.len();
    let max_val = get_max_value(arr);

    let mut radix_info = RadixInfo::new(n);

    let radix = DEFAULT_RADIX as ArrayElementTy;
    let mut exp: ArrayElementTy = 1;

    while (max_val / exp) > 0 {
        for &x in arr.iter() {
            let r = ((x / exp) % radix) as usize;
            let bucket = &mut radix_info.arr[r];
            bucket.elements[bucket.count] = x;
            bucket.count += 1;
        }

        let mut k = 0;
        for bucket in &radix_info.arr {
            for &x in &bucket.elements[..bucket.count] {
                arr[k] = x;
                k += 1;
            }
        }

        let seq_no = IMG_COUNT.fetch_add(1, Ordering::Relaxed);
        array_gen_one_image(SORT_ALG_NAME, IMG_FILE_PREFIX, seq_no, &radix_info);

        print_array(arr);

        // reset the counters
        for bucket in radix_info.arr.iter_mut() {
            bucket.count = 0;
        }

        exp *= radix;
    }
}

pub fn test_radix_sort() {
    let mut arr: [ArrayElementTy; 11] = [22, 45, 308, 90, 9024, 24, 2, 64, 17, 20, 0];

    println!("Before sorting:");
    print_array(&arr);

    radix_sort(&mut arr);

    println!("After sorting:");
    print_array(&arr);
}
