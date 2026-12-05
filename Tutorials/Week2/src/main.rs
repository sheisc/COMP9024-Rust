// Bubble Sort (Rust port of BubbleSort.c)

/*
    Swap the values of the two integer variables referred to by pa and pb, respectively.

    In Rust, two mutable references into the same slice can't coexist,
    so callers typically use slice::swap(i, j); this helper mirrors the C version
    for separate variables.
 */
#[allow(dead_code)]
fn swap(pa: &mut i32, pb: &mut i32) {
    std::mem::swap(pa, pb);
}

/*
  Why swap2(a: i32, b: i32) doesn't work?

    Only the values of the two parameters a and b (copies) are swapped.
 */
fn swap2(mut a: i32, mut b: i32) {
    println!("a = {}, b = {}", a, b);
    let tmp = a;
    a = b;
    b = tmp;
    println!("a = {}, b = {}", a, b);
}

/*
    Print the values of the n integers in the slice ptr:

        ptr[0],  ptr[1],    ptr[2],    ...,  ptr[n-1]
 */
fn print_array(ptr: &[i32]) {
    for x in ptr {
        print!("{} ", x);
    }
    println!();
}

/*
    Bubble sort the n numbers in ptr.
    The elements are sorted in ascending order (from the least to the greatest).
 */
fn bubble_sort(ptr: &mut [i32]) {
    let n = ptr.len() as i32;
    /*
        1. i_max represents the max value of i in a pass
              (in the following "if ptr[i] > ptr[i+1]")

        2. (n-1) passes needed in Bubble Sort
     */
    let mut i_max = n - 2;
    while i_max >= 0 {
        // (n-1) passes
        // println!() is quite useful in observing the behavior of a program
        println!("............... iMax = {} ...............\n", i_max);
        print_array(&ptr[..(i_max + 2) as usize]);
        println!("\n");

        // i is in [0, i_max] in the current pass
        for i in 0..=i_max as usize {
            if ptr[i] > ptr[i + 1] {
                ptr.swap(i, i + 1);

                println!("After swapping ptr[{}] and ptr[{}]:", i, i + 1);
                print_array(&ptr[..(i_max + 2) as usize]);
                println!();
            }
        }
        i_max -= 1;
    }
}

/*
// Exercise (Q1-Q5): complete the code below, then uncomment the call in main().

fn is_less(a: i32, b: i32) -> bool {
    a < b
}

fn is_larger(a: i32, b: i32) -> bool {
    a > b
}

// A function pointer type, which points to a function
type ComparatorFuncPtr = fn(i32, i32) -> bool;

fn bubble_sort2(ptr: &mut [i32], compare: ComparatorFuncPtr) {
    let n = ptr.len() as i32;
    let mut i_max = n - 2;
    while i_max >= 0 {
        let mut i = 0;
        while ____Q1_____ {
            if _____Q3_____ {
                ____Q4____;
            }
            _____Q2____;
        }
        i_max -= 1;
    }
}

fn test_bubble_sort2() {
    let mut arr = [30, 50, 20, 10, 60, 40];

    // a function pointer variable which points to the function is_larger()
    let mut fptr: ComparatorFuncPtr = is_larger;
    println!("Before sorting:");
    print_array(&arr);
    bubble_sort2(&mut arr, fptr);
    // in ascending order
    println!("After sorting:");
    print_array(&arr);

    // a function pointer variable which points to the function is_less()
    fptr = ____Q5____;
    println!("\nBefore sorting:");
    print_array(&arr);
    bubble_sort2(&mut arr, fptr);
    // in descending order
    println!("After sorting:");
    print_array(&arr);
}
*/

fn main() {
    // Let the compiler determine the number of array elements for us.
    let mut arr = [30, 50, 20, 10, 60, 40];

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
    // The values of i and j are passed (copied).
    swap2(i, j);
    println!("i = {}, j = {}\n", i, j);

    println!(
        "After completing the code in Q1-Q5 (main.rs), please also uncomment line {} in {}:\n",
        line!() + 3,
        file!()
    );
    //test_bubble_sort2();
}
