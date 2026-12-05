/*
    Swap the values of the two integer variables referenced by pa and pb, respectively.
    (In C, pointers int *pa and int *pb are used; in Rust, mutable references.)
 */
fn swap(pa: &mut i32, pb: &mut i32) {
    let tmp = *pa;
    *pa = *pb;
    *pb = tmp;
}

/*
  Why swap2(a, b) doesn't work?

    Only the values of the two parameters a and b are swapped
    (they are copies of the caller's variables).
 */
#[allow(unused_assignments)]
fn swap2(mut a: i32, mut b: i32) {
    println!("a = {}, b = {}", a, b);
    let tmp = a;
    a = b;
    b = tmp;
    println!("a = {}, b = {}", a, b);
}

/*
    fn print_array(arr: &[i32])

        Print the values of the n integers in the slice arr:

            arr[0],  arr[1],    arr[2],    ...,  arr[n-1]
 */
fn print_array(arr: &[i32]) {
    for x in arr {
        print!("{} ", x);
    }
    println!();
}

/*
    Bubble sort the n numbers in arr.
    The elements are sorted in an ascending order (from the least to the greatest).
 */
fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len() as i32;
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
        for i in 0..=i_max as usize {
            if arr[i] > arr[i + 1] {
                // split_at_mut() gives two non-overlapping mutable references
                let (lo, hi) = arr.split_at_mut(i + 1);
                swap(&mut lo[i], &mut hi[0]);

                println!("After swapping ptr[{}] and ptr[{}]:", i, i + 1);
                print_array(&arr[..(i_max + 2) as usize]);
                println!();
            }
        }
        i_max -= 1;
    }
}

fn main() {
    let mut arr: [i32; 6] = [30, 50, 20, 10, 60, 40];

    println!("Before sorting:");
    print_array(&arr);
    bubble_sort(&mut arr);
    println!("After sorting:");
    print_array(&arr);

    println!("\n\nWhy Swap2(i, j) doesn't work?\n");
    let i = 20;
    let j = 24;
    println!("i = {}, j = {}\n", i, j);
    println!("\nSwap2(i, j)");
    // The values of i and j are passed.
    swap2(i, j);
    println!("i = {}, j = {}\n", i, j);
}
