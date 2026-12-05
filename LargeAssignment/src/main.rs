//! SCC: a "Simple C Compiler" which generates x86_64 assembly code.

/// We expect that the current token in the input stream is tk (see Scc::do_expect()).
/// file!() and line!() play the role of __FILE__ and __LINE__ in C.
macro_rules! expect {
    ($s:expr, $tk:expr) => {
        $s.do_expect(file!(), line!(), $tk)
    };
}

mod decl;
mod emit;
mod error;
mod expr;
mod func;
mod lex;
mod stmt;

use emit::*;
use func::AstFuncDefNode;
use lex::*;
use std::fs::File;
use std::io::{BufWriter, Read};


/// The state of the compiler.
/// (The C version keeps these in global/static variables spread over its modules.)
pub struct Scc {
    /// lex.c: the scanner and the input file information
    pub lexer: Lexer,
    /// lex.c: the current token
    pub cur_token: Token,
    /// expr.c: the offset in the function frame
    pub offset: i32,
    /// expr.c: the number of temporary variables
    pub tmp_no: i32,
    /// stmt.c: the number of labels
    pub label_no: i32,
    /// func.c: the function definition we are parsing/emitting
    pub cur_func: Option<AstFuncDefNode>,
    /// emit.c: where the assembly code goes
    pub emitter: Emitter,
}

impl Scc {
    /// Read the next token from the input file and save it in cur_token.
    pub fn next_token(&mut self) {
        self.cur_token = self.lexer.get_token();
    }

    /// Report an error (with the current input file and line) and exit.
    pub fn error(&self, scc_file: &str, scc_line: u32, msg: &str) -> ! {
        error::error(&self.lexer.io, scc_file, scc_line, msg.as_bytes())
    }
}

// scc source code in memory (see the comments in init_scc().)
#[allow(dead_code)]
const SRC_CODE: &str = "main() { long year; year = 2024; output(year); return 0;}";

/*
    1. When the number of command-line arguments is 2,
     e.g.,

        ./scc ./tests/Factorial.scc

     scc will open the input file specified in arg[1] ("./tests/Factorial.scc")
     and
     creat/open an output file ("./tests/Factorial.scc.s") for saving the assembly code generated.


    2. In other cases,
     scc will read the source code from the standard input (from the keyboard),
     and write the assembly code generated to the standard output (to the screen).

     But SHELL allows us to do I/O redirection.
     In the following command, the standard input will be redirected to "./tests/Factorial.scc"
     and the standard output will be "./tests/Factorial.scc.s".

        ./scc < ./tests/Factorial.scc > ./tests/Factorial.scc.s

     So, scc will read from "./tests/Factorial.scc" and write to "./tests/Factorial.scc.s".

    3.
    std::io::stdin()/stdout()/stderr() stand for Standard Input/Output/Error.
 */
fn init_scc(args: &[String]) -> Scc {
    let (src, out, echo, name): (Box<dyn Read>, Box<dyn std::io::Write>, bool, String) =
        if args.len() == 2 {
            let no_line = SccIoFileInfo { input_file_name: args[1].clone(), cur_line: 0 };
            let src = match File::open(&args[1]) {
                Ok(f) => f,
                Err(_) => error::error(
                    &no_line,
                    file!(),
                    line!(),
                    format!("Can't open the input file '{}'\n", args[1]).as_bytes(),
                ),
            };
            // Demo.scc  ---> Demo.scc.s
            let output_file_name = format!("{}.s", args[1]);
            let out = match File::create(&output_file_name) {
                Ok(f) => f,
                Err(_) => error::error(
                    &no_line,
                    file!(),
                    line!(),
                    format!("Can't open the output file'{}'\n", output_file_name).as_bytes(),
                ),
            };
            (Box::new(src), Box::new(BufWriter::new(out)), true, args[1].clone())
        } else {
            // Use the default stand input/output
            /***************************************************
              If you want to get the next char from memory, rather than stdin,
              just use:
                  Box::new(SRC_CODE.as_bytes())
              as the source.
             ***************************************************/
            (
                Box::new(std::io::stdin()),
                Box::new(BufWriter::new(std::io::stdout())),
                false,
                "stdin".to_string(),
            )
        };
    Scc {
        lexer: Lexer::new(Some(src), &name),
        cur_token: Token::default(),
        offset: 0,
        tmp_no: 0,
        label_no: 0,
        cur_func: None,
        emitter: Emitter { out, echo_to_stdout: echo },
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut scc = init_scc(&args);

    /**************************************************************************
     1. Create an AST tree
     **************************************************************************/
    scc.next_token();
    let decls = scc.global_decl_statements();
    let funcs = scc.function_definitions();
    expect!(scc, TK_EOF);

    emit_introduction!(scc, "# **************************** Auto-Generated by scc  *******************************#");
    emit_introduction!(scc, "#                                                                                    #");
    emit_introduction!(scc, "# 1. For better understanding of C, recursion, call stack, tree and linked list.     #");
    emit_introduction!(scc, "#                                                                                    #");
    emit_introduction!(scc, "# 2. No code optimization.                                                           #");
    emit_introduction!(scc, "#                                                                                    #");
    emit_introduction!(scc, "# 3. Three columns in the assembly file: assembly code, IR, and comments             #");
    emit_introduction!(scc, "#                                                                                    #");
    emit_introduction!(scc, "#                                                           COMP9024                 #");
    emit_introduction!(scc, "# ***********************************************************************************#\n\n\n");

    emit_comments!(scc, "# Data Section");
    /*******************************************************
        .data
        .input_fmtstr:	.string	"%ld"
        .output_fmtstr:	.string	"%ld\012"
     ********************************************************/
    emit_label!(scc, ".data");
    emit_assembly!(scc, "{}: .string \"%ld\"", INPUT_FORMAT_STR_NAME);
    emit_assembly!(scc, "{}: .string \"%ld\\012\"", OUTPUT_FORMAT_STR_NAME);

    /**************************************************************************
        2. Traverse the created AST tree
     **************************************************************************/
    scc.emit_statement_node(Some(&decls));
    /*********************************
        .text
        .globl	main
        main:
    **********************************/
    scc.emit_func_def_nodes(funcs);
    /*
        Make the CSE vx19 machine happy.
              .section	.note.GNU-stack,"",@progbits
        Otherwise, it complains:
           /usr/bin/ld: warning: /tmp/ccbrczqL.o: missing .note.GNU-stack section implies executable stack
           /usr/bin/ld: NOTE: This behaviour is deprecated and will be removed in a future version of the linker
     */
    emit_assembly!(scc, "\n\n   .section .note.GNU-stack,\"\",@progbits\n");
    // Flush/close the output.
    // Heap memory is released automatically when the AST is dropped.
    scc.emitter.flush();
}
