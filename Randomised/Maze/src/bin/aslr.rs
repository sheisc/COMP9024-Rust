// Address Space Layout Randomization (ASLR): run it several times and
// observe that the address of a local variable changes.
fn main() {
    let year: i32 = 2024;
    println!("&year == {:p} ", &year);
}
