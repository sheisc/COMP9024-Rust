mod int2str;
mod stack;

use int2str::print_integer;
use stack::StackItem;

fn main() {
    let x: StackItem = 20249024;

    print_integer(x, 10);
    print_integer(x, 16);
    print_integer(x, 8);
    print_integer(x, 2);
}
