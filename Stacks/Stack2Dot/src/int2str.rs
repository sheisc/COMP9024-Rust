use crate::stack::{Stack, StackItem};
use std::sync::atomic::{AtomicI64, Ordering};

/*
    Print the prefix

    0x
        hex
    0b
        bin
    0o
        oct
 */
fn print_prefix(base: StackItem) {
    if base != 10 {
        match base {
            2 => print!("0b"),  // 0b
            8 => print!("0o"),  // 0o
            16 => print!("0x"), // 0x
            _ => {}
        }
    }
}

static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

fn gen_image(stack: &Stack) {
    let seq = IMG_COUNT.fetch_add(1, Ordering::Relaxed);
    stack.gen_one_image("Stack", "images/Stack", seq);
}

/*
    Print the hexadecimal/decimal/octal/binary representation (specified by base) of an integer x.

    @x
        the integer to be printed
    @base
        2, 8, 10, 16


    Similar with the following python code.

        $ python3

        >>> x = 20249024

        >>> hex(x)
        '0x134f9c0'

        >>> oct(x)
        '0o115174700'

        >>> bin(x)
        '0b1001101001111100111000000'
 */
pub fn print_integer(x: StackItem, base: i32) {
    let mut stack = Stack::new();

    let mut x = x.abs();
    let base = base.abs();

    println!("------------- x = {}, base = {} -------------\n", x, base);

    gen_image(&stack);
    // push the remainders onto the stack
    while x != 0 {
        let r = (x % base as StackItem) as i32;
        x /= base as StackItem;
        println!("push {}", r);
        stack.push(r as StackItem);
        //
        gen_image(&stack);
    }

    print!("\n\nAfter popping (First In Last Out):\n\n");
    print_prefix(base as StackItem);
    // output the remainders in the FILO order
    while !stack.is_empty() {
        let r = stack.pop();
        gen_image(&stack);

        // see https://www.asciitable.com/
        if r <= 9 {
            // 1 --> '1' (0x31, 49); ...
            // 1 + 48 == 49
            print!("{}", (r + 48) as u8 as char);
        } else if r <= 15 {
            // 10 --> 'A' (0x41, 65);  11 --> 'B', ...
            // 10 + 55 == 65
            print!("{}", (r + 55) as u8 as char);
        } else {
            // unknown base
            print!("?");
        }
    }
    // ReleaseStack(): the stack is dropped at the end of this scope
    println!();
}
