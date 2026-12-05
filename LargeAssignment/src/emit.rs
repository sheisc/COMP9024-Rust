//! For emitting output (x86_64 assembly) after visiting the tree.

use crate::func::AstFuncDefNode;
use std::io::Write;

/*******************************************************
    .data
    .input_fmtstr:	.string	"%ld"
    .output_fmtstr:	.string	"%ld\012"
 *******************************************************/
pub const INPUT_FORMAT_STR_NAME: &str = ".input_fmtstr";
pub const OUTPUT_FORMAT_STR_NAME: &str = ".output_fmtstr";

const WHITE_SPACE_STRING: &str = "        ";

/*
    16-byte aligned

    For example, when ALIGN is 4,
        16 = 2 * 2 * 2 * 2 = pow(2, 4) = 2**4 (python style)
           = (1 << 4)

    we will have

        stack_size_aligned(6)  ---> 16
        stack_size_aligned(16) ---> 16
        stack_size_aligned(18) ---> 32
        stack_size_aligned(20) ---> 32

    Low-level bit operations, you can skip the following detail.

    To keep it simple, let us assume an integer is only 8-bit long here.

    For example, when s is 6,

    1.
        s =  00000110

    2. (1 << ALIGN) - 1)  when ALIGN is 4

        (1 << ALIGN) - 1) = 15 = 00001111

    3. !((1 << ALIGN) - 1)     (~ in C)

        !((1 << ALIGN) - 1) = 11110000

    4. ((1 << ALIGN) - 1) + (s)

           00000110
         + 00001111
         ------------------
           00010101

    5. (((1 << ALIGN) - 1) + (s)) & (!((1 << ALIGN) - 1))

           00010101
        &  11110000
        ----------------
           00010000      =  16

    So, we have
        stack_size_aligned(6)  ---> 16
 */
const ALIGN: i32 = 4;
fn stack_size_aligned(s: i32) -> i32 {
    (((1 << ALIGN) - 1) + s) & !((1 << ALIGN) - 1)
}

/// Where the generated assembly goes.
pub struct Emitter {
    /// stdout, or e.g. "./tests/Factorial.scc.s"
    pub out: Box<dyn Write>,
    /// When the assembly goes to a file, also write it to stdout for debugging scc
    pub echo_to_stdout: bool,
}

impl Emitter {
    pub fn flush(&mut self) {
        let _ = self.out.flush();
        let _ = std::io::stdout().flush();
    }

    /*
        The C version uses a variadic function DoEmitAssembly(indents, fmt, ...)
        together with variadic macros (EmitAssembly(...), EmitComments(...), ...).
        In Rust, the macros below call format!() and pass the resulting string here.
     */
    pub fn do_emit_assembly(&mut self, indents: usize, s: &str) {
        let line = format!("{}{}\n", WHITE_SPACE_STRING.repeat(indents), s);
        let _ = self.out.write_all(line.as_bytes());
        // Write output to stdout for debugging scc
        if self.echo_to_stdout {
            let _ = std::io::stdout().write_all(line.as_bytes());
        }
    }
}

/// Assembly instructions are indented by one level.
macro_rules! emit_assembly {
    ($s:expr, $($arg:tt)*) => { $s.emitter.do_emit_assembly(1, &format!($($arg)*)) };
}
/// Comments are put in the third column.
macro_rules! emit_comments {
    ($s:expr, $($arg:tt)*) => { $s.emitter.do_emit_assembly(9, &format!($($arg)*)) };
}
/// Labels are not indented.
macro_rules! emit_label {
    ($s:expr, $($arg:tt)*) => { $s.emitter.do_emit_assembly(0, &format!($($arg)*)) };
}
macro_rules! emit_introduction {
    ($s:expr, $($arg:tt)*) => { $s.emitter.do_emit_assembly(0, &format!($($arg)*)) };
}
/// The IR is put in the second column.
macro_rules! emit_ir {
    ($s:expr, $($arg:tt)*) => { $s.emitter.do_emit_assembly(5, &format!($($arg)*)) };
}

pub(crate) use {emit_assembly, emit_comments, emit_introduction, emit_ir, emit_label};

use crate::expr::{CPU_WORD_SIZE_IN_BYTES, NUM_OF_ARGS_IN_REGS};
use crate::Scc;

impl Scc {
    pub fn emit_prologue(&mut self, func: &AstFuncDefNode) {
        /***********************************************************
            Generating the following assembly code at the entry of a function:

            Two physical registers in x86_64 are used to access the call stack.
            See the stack layout in func.rs for more about rbp.

            rbp
                  the frame pointer
            rsp
                  the stack pointer

            Example:

              pushq %rbp
              movq %rsp, %rbp
              subq $80, %rsp
            ----------------------------------------------------------------
            The layout of a call stack when we are just entering a function.
            The return address (an address in the code section) on the above call stack
            is pushed implicitly by the call instruction,
            such that when the callee returns, the control flow can go back to caller's code.

            High
                        |             |  <----- caller's frame pointer rbp (active rbp)
                        |  caller's   |
                        |   frame     |
                        |             |
                        |__ret_addr___|  <----- rsp
                        |             |
            Low

                          Call Stack       (The unseen but maybe the most important stack)

            (1) pushq %rbp

                Save the caller's rbp (frame pointer)

                        |             |  <----- caller's frame pointer rbp (active)
                        |  caller's   |
                        |   frame     |
                        |             |
                        |__ret_addr___|
                        |caller's rbp |  <----- rsp
                        |             |

            (2) movq %rsp, %rbp

                Set callee's frame pointer by copying rsp to rbp

                        |             |  <----- caller's frame pointer rbp  (inactive)
                        |  caller's   |
                        |   frame     |
                        |             |
                        |__ret_addr___|
                        |caller's rbp |  <----- rsp | callee's frame pointer rbp (active rbp)
                        |             |


            (3) subq $80, %rsp

                Allocate enough stack space for local variables, temporary variables, ....
                The x86_64 call stack grows from high to low.
                So a subq instruction (subtraction) will allocate stack space for the callee.

                High
                        |             |  <----- caller's frame pointer rbp (inactive)
                        |  caller's   |
                        |   frame     |
                        |             |
                        |__ret_addr___|
                        |caller's rbp |  <----- callee's frame pointer rbp (active rbp)
                        |             |
                        |  callee's   |
                        |   frame     |
                        |             |
                        |             |  <-----  rsp
                Low
            -----------------------------------------------------------
          ************************************************************/
        emit_comments!(self, "# Function Prologue");
        emit_assembly!(self, "pushq %rbp");
        emit_assembly!(self, "movq %rsp, %rbp");
        if func.frame_size != 0 {
            emit_comments!(self, "# Frame size = {}", func.frame_size);
            emit_comments!(
                self,
                "# Number of Parameters/Locals/Temps = {}({} registers), {}, {}",
                func.paras.len(),
                NUM_OF_ARGS_IN_REGS,
                func.local_vars.len(),
                func.tmp_var_num
            );
            // See the stack memory layout in func.rs
            let result = (NUM_OF_ARGS_IN_REGS + func.local_vars.len() as i32 + func.tmp_var_num)
                * CPU_WORD_SIZE_IN_BYTES;
            emit_comments!(
                self,
                "# Frame size = ({} + {} + {}) * {} = {}",
                NUM_OF_ARGS_IN_REGS,
                func.local_vars.len(),
                func.tmp_var_num,
                CPU_WORD_SIZE_IN_BYTES,
                result
            );
            emit_comments!(self, "# 16-byte-aligned frame size = {}", stack_size_aligned(func.frame_size));
            emit_assembly!(self, "subq ${}, %rsp", stack_size_aligned(func.frame_size));
        }
        emit_comments!(self, "\n");
    }

    pub fn emit_epilogue(&mut self) {
        /********************************
          Generating the following assembly code at the exit of a function:

          Example:

            movq %rbp, %rsp
            popq %rbp
            ret

          The stack layout before the function returns.

              High
                    |             |  <----- caller's frame pointer rbp (inactive)
                    |  caller's   |
                    |   frame     |
                    |             |
                    |__ret_addr___|
                    |caller's rbp |  <----- callee's frame pointer rbp (active rbp)
                    |             |
                    |  callee's   |
                    |   frame     |
                    |             |
                    |             |  <-----  rsp
              Low
                        Call Stack

          (1) movq %rbp, %rsp

              Release the stack space allocated to callee, by copying %rbp to %rsp

              High
                    |             |  <----- caller's frame pointer rbp (inactive)
                    |  caller's   |
                    |   frame     |
                    |             |
                    |__ret_addr___|
                    |caller's rbp |  <----- callee's frame pointer rbp (active rbp) | rsp
                    |             |
                    |  callee's   |
                    |   frame     |
                    |             |
                    |             |  <-----
              Low

          (2) popq %rbp

              Restore the caller's frame pointer.
              Implicitly, rsp is increased by 8.
              Now, all the local variables in the callee function are released.

              High
                    |             |  <----- caller's frame pointer rbp (active rbp)
                    |  caller's   |
                    |   frame     |
                    |             |
                    |__ret_addr___|  <----- rsp
                    |caller's rbp |
                    |             |
                    |             |
              Low

          (3) ret

              The return value has been saved in the %rax register by the callee before it returns.
              The ret instruction will pop the return address to the instruction pointer register %rip.
              Then the control flow will go back to the caller function.
              Again, rsp += 8

              High
                    |             |  <----- caller's frame pointer rbp (active rbp)
                    |  caller's   |
                    |   frame     |
                    |             |  <----- rsp
                    |__ret_addr___|
                    |caller's rbp |
                    |             |
                    |             |
              Low

          -------------------------------------------------------------

          Sidetrack:

          C Example:
                    long f() {
                      ...
                      return 9024;
                    }

                    void g() {
                      ...
                      n = f();          // we are here in C
                    }
          --------------------------------------------------------------
          Assembly code in code section

              g:
                      ...
                      call f            # we are here in assembly
          ret_addr:
                      movq %rax, n      # move the return value to n
                      ....
          ---------------------------------
              f:
                      pushq %rbp        # Prologue
                      movq %rsp, %rbp
                      subq $80, %rsp
                      ...
                      movq $9024, %rax

                      movq %rbp, %rsp   # Epilogue
                      popq %rbp
                      ret
          ----------------------------------------------------------------
        *********************************/
        emit_comments!(self, "# Function Epilogue");
        emit_assembly!(self, "movq %rbp, %rsp");
        emit_assembly!(self, "popq %rbp");
        emit_assembly!(self, "ret");
        emit_comments!(self, "\n");
    }
}
