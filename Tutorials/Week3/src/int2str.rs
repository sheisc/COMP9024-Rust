use crate::stack::{Stack, StackItemT};

/*
    Print the prefix

    0x
        hex
    0b
        bin
    0o
        oct
 */
fn print_prefix(base: StackItemT) {
    match base {
        2 => print!("0b"),
        8 => print!("0o"),
        16 => print!("0x"),
        _ => {}
    }
}

/*
    Print the hexadecimal/decimal/octal/binary representation (specified by base) of an integer x.

    @x
        the integer to be printed
    @base
        2, 8, 10, 16

    Similar with the following python code.

        >>> x = 20249024
        >>> hex(x)
        '0x134f9c0'
        >>> oct(x)
        '0o115174700'
        >>> bin(x)
        '0b1001101001111100111000000'
 */
pub fn print_integer(x: StackItemT, base: i32) {
    let mut stack = Stack::new();
    let mut x = x.abs();
    let base = base.abs();

    println!("------------- x = {}, base = {} -------------\n", x, base);

    // push the remainders onto the stack
    loop {
        let r = x % base as StackItemT;
        x /= base as StackItemT;
        println!("push {}", r);
        stack.push(r);
        if x == 0 {
            break;
        }
    }

    println!("\n\nAfter popping (First In Last Out):\n");
    print_prefix(base as StackItemT);
    // output the remainders in the FILO order
    while !stack.is_empty() {
        let r = stack.pop();
        // see https://www.asciitable.com/
        if r <= 9 {
            // 1 --> '1' (0x31, 49); ...
            print!("{}", (r as u8 + 48) as char);
        } else if r <= 15 {
            // 10 --> 'A' (0x41, 65);  11 --> 'B', ...
            print!("{}", (r as u8 + 55) as char);
        } else {
            // unknown base
            print!("?");
        }
    }
    println!();
}
