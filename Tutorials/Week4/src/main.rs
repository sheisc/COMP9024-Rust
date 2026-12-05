/*
                    How to use

    $ make

    $ ./main

    "3000 + (1000 + 2000) * 2 + 6 * 4"

    t1 = 1000 + 2000
    t2 = t1 * 2
    t0 = 3000 + t2
    t4 = 6 * 4
    t3 = t0 + t4

    eval("3000 + (1000 + 2000) * 2 + 6 * 4") == 9024
 */
mod error;
mod expr;
mod lex;
mod tokens;

use expr::{eval_expression, Parser};
use lex::{Lexer, TokenKind};

// source code in memory
// static SRC_CODE: &str = "3000 + (1000 + 2000) * 2 + 6 * 4";
static SRC_CODE: &str = "9000 + (6 * 4)";

// get the next char from memory (None stands for EOF)
fn next_char_from_mem() -> Box<dyn FnMut() -> Option<u8>> {
    let mut i = 0;
    Box::new(move || {
        let ch = SRC_CODE.as_bytes().get(i).copied();
        i += 1;
        ch
    })
}

// get the next char from stdin (alternative input source)
#[allow(dead_code)]
fn next_char_from_input_file() -> Box<dyn FnMut() -> Option<u8>> {
    use std::io::Read;
    let mut bytes = std::io::stdin().bytes();
    Box::new(move || bytes.next().and_then(|r| r.ok()))
}

fn main() {
    // The source code to be parsed
    println!("\"{}\" \n", SRC_CODE);
    // Initialize the lexical analysis
    let mut parser = Parser::new(Lexer::new(next_char_from_mem()));
    // Get the first token
    parser.lex.next_token();
    // Create a tree by parsing the arithmetic expression
    let expr = parser.expression();
    parser.lex.expect(TokenKind::TK_EOF);
    // Perform a postorder traversal of the tree
    let result = eval_expression(&expr);
    // Output the result
    println!("\neval(\"{}\") == {}", SRC_CODE, result);
    // The heap memory (the tree) is freed automatically when `expr` goes out of scope.
}
