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
mod queue;

use expr::{bi_tree_gen_one_image, Evaluator, Parser};
use lex::{Lexer, TokenKind};

// source code in memory
static SRC_CODE: &str = "3000 + (1000 + 2000) * 2 + 6 * 4";
// static SRC_CODE: &str = "9000 + (6 * 4)";

// get the next char from memory (None stands for EOF)
fn next_char_from_mem() -> Box<dyn FnMut() -> Option<u8>> {
    let mut i = 0;
    Box::new(move || {
        let ch = SRC_CODE.as_bytes().get(i).copied();
        i += 1;
        ch
    })
}

#[allow(dead_code)]
// get the next char from stdin
fn next_char_from_input_file() -> Box<dyn FnMut() -> Option<u8>> {
    use std::io::Read;
    Box::new(|| {
        let mut buf = [0u8; 1];
        match std::io::stdin().read(&mut buf) {
            Ok(1) => Some(buf[0]),
            _ => None,
        }
    })
}

// create a sub-directory 'images' (if it is not present) in the current directory,
// and remove the *.dot and *.png files in it
fn prepare_images_dir() {
    let _ = std::fs::create_dir_all("images");
    if let Ok(entries) = std::fs::read_dir("images") {
        for e in entries.flatten() {
            let p = e.path();
            if matches!(p.extension().and_then(|s| s.to_str()), Some("dot") | Some("png")) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

fn main() {
    prepare_images_dir();

    // The source code to be parsed
    println!("\"{}\" \n", SRC_CODE);
    // Initialize the lexical analysis
    let mut parser = Parser::new(Lexer::new(next_char_from_mem()));
    // Get the first token
    parser.lex.next_token();
    // Create a tree by parsing the arithmetic expression
    let expr = parser.expression();
    parser.lex.expect(TokenKind::Eof);

    bi_tree_gen_one_image(&expr, "BiTree", "images/BiTree", 0);

    // Perform a postorder traversal of the tree
    let result = Evaluator::new().eval_expression(&expr, &expr);
    // Output the result
    println!("\neval(\"{}\") == {}", SRC_CODE, result);
    // The heap memory is freed when expr goes out of scope
}
