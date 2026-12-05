mod vector;

use vector::{create_double_vector, create_long_vector, Vector};

/// Like `#define PrintVector(type) Print##type##Vector` in C, this macro generates one
/// print function per element type, each with its own format.
macro_rules! print_vector {
    ($name:ident, $t:ty, $fmt:literal) => {
        fn $name(vec: &Vector<$t>) {
            for i in 0..vec.size() {
                print!($fmt, vec.get(i));
            }
            println!();
        }
    };
}

print_vector!(print_long_vector, i64, "{} ");
print_vector!(print_double_vector, f64, "{:.6} ");

fn main() {
    // a vector of integers
    let mut vec1 = create_long_vector();
    vec1.append(10);
    vec1.append(20);
    print_long_vector(&vec1);
    drop(vec1);

    // a vector of doubles
    let mut vec2 = create_double_vector();
    vec2.append(300.0);
    vec2.append(3.14);
    print_double_vector(&vec2);
    drop(vec2);
}
