/*
    Time complexity:
        O(1)

    Get the array element at the specified index i
 */
fn get_array_element(arr: &[i32], i: usize) -> i32 {
    println!("*******************  GetArrayElement(): O(1) **********************");
    assert!(i < arr.len());
    arr[i]
}

/*
    Time complexity:
        O(n)

    Get the sum of all array elements.
 */
fn get_sum(arr: &[i32]) -> i32 {
    let mut res = 0;
    println!("*******************  GetSum(): O(n) **********************");
    for x in arr {
        res += x;
    }
    res
}

/*
    Time complexity:
        O(log(n))

    Binary search, also known as half-interval search or logarithmic search,
    is a search algorithm that finds the position of a target value within a sorted array.
    It compares the target value to the middle element of the array.

    In this function, the input array should be sorted in an ascending order.

        arr[0], arr[1], ..., arr[n-1]

    @return
        the index of the array element whose value is @target_val, if found;
        otherwise, -1 is returned.

    Suppose n is 8,  where log(8) == 3

    Pass 1:

        arr[0]  arr[1]  arr[2]  arr[3]  arr[4]  arr[5]  arr[6]  arr[7]

        mid = (0 + 7) / 2 = 3

    Pass 2:

        arr[4]  arr[5]  arr[6]  arr[7]

        mid = (4 + 7) / 2 = 5

    Pass 3:
        arr[6]  arr[7]

        mid = (6 + 7) / 2 = 6

    Pass 4:
        arr[7]

        mid = (7 + 7) / 2 = 7


    At most (log(n) + 1) iterations needed in the while loop, as we always chose
    the larger half interval (worse case) in each pass.

    So, the time complexity of binary search is O(log(n)).
 */
fn binary_search(arr: &[i32], target_val: i32) -> i32 {
    // signed indices, as right may become -1
    let mut left: i32 = 0;
    let mut right: i32 = arr.len() as i32 - 1;
    println!("*******************  Binary Search: O(log(n)) **********************");

    while left <= right {
        let mid = (left + right) / 2;
        println!("left = {}, mid = {}, right = {}", left, mid, right);

        if arr[mid as usize] == target_val {
            return mid;
        }
        if arr[mid as usize] < target_val {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }
    // Not found
    -1
}

// the order of a square matrix
const N: usize = 4;
type Matrix = [[i32; N]; N];

/*
    O(n*n*n)

    In mathematics, a square matrix is a matrix with the same number of rows and columns.

    An n-by-n matrix is known as a square matrix of order n.
 */
fn square_matrix_multiply(mat1: &Matrix, mat2: &Matrix, res: &mut Matrix) {
    print!("*******************  SquareMatrixMultiply: O(n*n*n) **********************\n\n\n");
    for i in 0..N {
        for j in 0..N {
            res[i][j] = 0;
            for k in 0..N {
                res[i][j] += mat1[i][k] * mat2[k][j];
            }
        }
    }
}

const MAT1: Matrix = [[2, 0, 0, 1], [0, 3, 0, 2], [0, 0, 1, 3], [0, 0, 0, 1]];

const MAT2: Matrix = [
    [10, 20, 30, 40],
    [10, 20, 30, 40],
    [10, 20, 30, 40],
    [1, 1, 1, 1],
];

/*
    Time complexity:

        O(n*n)
 */
fn print_matrix(res: &Matrix) {
    println!("*******************  PrintMatrix: O(n*n) **********************");
    for row in res {
        for v in row {
            // C: printf("% 8d ", ...)
            print!("{:8} ", v);
        }
        println!();
    }
    println!();
}

/*
    Time complexity:

        O(n*(2**n))

    To simplify, let's assume that all elements in the array arr are distinct from each other.

    arr[3] = {20, 24, 90}

    ----------------------------
    curVal      SubSet
    ----------------------------
    000         {}
    001         {20}
    010         {24}
    011         {20, 24}
    100         {90}
    101         {20, 90}
    110         {24, 90}
    111         {20, 24, 90}
    ----------------------------
 */
fn print_sub_sets(arr: &[i32]) {
    let n = arr.len();
    println!("*******************  PrintSubSets: O(n*(2**n))    **********************");
    assert!(n < 32);
    // (1 << n) is  2**n
    let max_val: u32 = 1 << n;

    for cur_val in 0..max_val {
        // (2**n) iterations
        print!("{{ ");
        for (i, x) in arr.iter().enumerate() {
            // n iterations
            if (cur_val & (1 << i)) != 0 {
                print!("{} ", x);
            }
        }
        println!("}}");
    }
}

fn print_array(arr: &[i32]) {
    for x in arr {
        print!("{} ", x);
    }
    println!();
}

/*
    Time complexity:

        O(n!*n)

    Given n elements in an array arr,
    there are n! permutations and it requires O(n) time to print a permutation.

    To simplify, let's assume that all elements in the array arr are distinct from each other.
 */
fn print_permutations(arr: &mut [i32], left: usize, right: usize) {
    if left == right {
        print_array(arr);
        return;
    }
    // Depth first search in the call tree
    for i in left..=right {
        // Let arr[i] be the first element in [left, right]
        arr.swap(left, i);
        // recursively handle the (n-1) elements
        print_permutations(arr, left + 1, right);
        // Restore
        arr.swap(left, i);
    }
}

fn main() {
    let sorted_arr = [10, 20, 30, 40, 50, 60, 70, 80];

    let val = get_array_element(&sorted_arr, 0);
    print!("val = {}\n\n", val);

    let sum = get_sum(&sorted_arr);
    print!("sum = {}\n\n", sum);

    let pos = binary_search(&sorted_arr, 90);
    print!("\npos = {}\n\n", pos);

    let mut res: Matrix = [[0; N]; N];
    print_matrix(&MAT1);
    print_matrix(&MAT2);
    square_matrix_multiply(&MAT1, &MAT2, &mut res);
    print_matrix(&res);

    println!("\n************************************************************************");
    let mut nums = [20, 24, 90];
    let n = nums.len();

    print_array(&nums);
    println!();

    print_sub_sets(&nums);

    println!("\n*******************  PrintPermutations: O(n*(n!)) **********************");
    print_permutations(&mut nums, 0, n - 1);
    println!();

    println!("\n************************************************************************");
    print_array(&nums);
    println!();
}
