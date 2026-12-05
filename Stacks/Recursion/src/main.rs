/****************************************************************************************
                Recursive functions and call stack

    1.  Observe the stack frames when calling a recursive function

    2.  Different versions/instances of the local variable 'n' in factorial(n)

    3.  The Memory Layout of a Linux Process (userspace)

                                                                    COMP9024

 ******************************************************************************************/

mod memory_layout;

fn factorial(n: i64) -> i64 {
    println!("Factorial(): n = {}, &n = {:p}", n, &n);
    if n <= 1 {
        // the base case for the recursive function
        1
    } else {
        let mut result = factorial(n - 1);
        result *= n;
        result
    }
}

fn main() {
    let n: i64 = 4;
    println!("main(): n = {}, &n = {:p}", n, &n);

    let x = factorial(n);

    println!("\nFactorial({}) = {}", n, x);

    memory_layout::test_memory_layout();
}
