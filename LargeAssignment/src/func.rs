//! Functions in SCC.

use crate::emit::*;
use crate::expr::*;
use crate::lex::*;
use crate::stmt::AstStmtNode;
use crate::Scc;

/*
    https://en.wikipedia.org/wiki/X86_calling_conventions
    See "System V AMD64 ABI"

    funcName (parameter1, parameter2, parameter3, parameter4, parameter5, parameter6,
              parameter7, parameter8, ...) {

    }

    --------------------------------------------------------------------

             The Stack Layout in SCC When A Function Is Called

   The offset of the 7th parameter, counting from 1

    ....
    parameter 8       --------  offset 24,  pushed by caller                 24(%rbp)
    parameter 7       --------  offset 16,  pushed by caller                 16(%rbp)
    return address    --------  offset 8                                     8 (%rbp)
    caller's rbp      --------  offset 0    <-------------------------------------------  callee's rbp
    parameter 1       --------  offset -8,        for rdi, saved by SCC,     -8(%rbp)
    parameter 2       --------  offset -16,       for rsi, saved by SCC,     -16(%rbp)
    parameter 3       --------  offset -24,       for rdx, saved by SCC,     -24(%rbp)
    parameter 4       --------  offset -32,       for rcx, saved by SCC,     -32(%rbp)
    parameter 5       --------  offset -40,       for r8,  saved by SCC,     -40(%rbp)
    parameter 6       --------  offset -48,       for r9,  saved by SCC,     -48(%rbp)
    ....
    local variables/temps
 */
const OFFSET_OF_PARAMETER_7: i32 = 16;

/*
    Abstract syntax tree node for a function definition.
 */
#[derive(Clone, Debug, Default)]
pub struct AstFuncDefNode {
    /// TK_FUNC
    pub op: TokenKind,
    /// Function's name
    pub value: Value,

    ///////////////////////////////////////////////
    // The local symbol table of the function:
    //
    //     paras and local_vars
    //
    ///////////////////////////////////////////////
    /// for function parameters (para_cnt == paras.len())
    pub paras: Vec<AstExprNode>,
    /// for local variables (local_vars_cnt == local_vars.len())
    pub local_vars: Vec<AstExprNode>,

    /// number of temporary variables
    pub tmp_var_num: i32,
    /// the frame size (including stack space needed for local and temporary variables)
    pub frame_size: i32,

    /// funcBody
    pub func_body: Option<Box<AstStmtNode>>,
}

/*
   Create an AST node for one function definition.
 */
fn create_func_def_node(func_id: &Token) -> AstFuncDefNode {
    AstFuncDefNode { op: TK_FUNC, value: func_id.value.clone(), ..Default::default() }
}

fn sanity_check(_func: &AstFuncDefNode) {
    // FIXME
    // check whether there are redefinitions of local variables and parameters.
}

impl Scc {
    /*
        FunctionDefinition:
          id(id, id, id, ..., id) {

          }
     */
    fn function_definition(&mut self) -> AstFuncDefNode {
        assert!(self.cur_token.kind == TK_ID);
        // cur_token contains the function's name.
        let mut func = create_func_def_node(&self.cur_token);
        self.next_token();
        expect!(self, TK_LPAREN);
        self.reset_frame_size();
        // This loop handles the parameters.
        while self.cur_token.kind == TK_ID {
            let para_cnt = func.paras.len() as i32;
            /*
                https://en.wikipedia.org/wiki/X86_calling_conventions

                 See "System V AMD64 ABI"

                 Also have a look at the comments for OFFSET_OF_PARAMETER_7.
                 To keep it simple, we save this information in the AST.
             */
            let offset = if para_cnt < NUM_OF_ARGS_IN_REGS {
                -((para_cnt + 1) * CPU_WORD_SIZE_IN_BYTES)
            } else {
                OFFSET_OF_PARAMETER_7 + (para_cnt - NUM_OF_ARGS_IN_REGS) * CPU_WORD_SIZE_IN_BYTES
            };
            func.paras.push(AstExprNode {
                op: TK_ID,
                value: self.cur_token.value.clone(),
                offset,
                ..Default::default()
            });
            if func.paras.len() > MAX_PARAMETER_CNT {
                self.error(file!(), line!(), &format!("only {} parameters allowed", MAX_PARAMETER_CNT));
            }
            self.next_token();
            if self.cur_token.kind == TK_COMMA {
                self.next_token();
                if self.cur_token.kind != TK_ID {
                    self.error(file!(), line!(), "',' redundant");
                }
            } else if self.cur_token.kind == TK_RPAREN {
                break;
            } else {
                self.error(file!(), line!(), "',' or ')' expected");
            }
        }
        expect!(self, TK_RPAREN);
        // To be used by the local symbol table lookups (see get_node_name_in_assembly())
        self.cur_func = Some(func);
        // Parse the function body
        let body = self.compound_statement();
        let mut func = self.cur_func.take().expect("current function");
        func.func_body = body;
        // To be simple,
        // after parsing a function definition, we also get its frame size in scc.
        func.frame_size = self.get_frame_size();
        func.tmp_var_num = self.get_tmp_var_num();
        sanity_check(&func);
        func
    }

    /*
        FunctionDefinitions:
          FunctionDefinition  FunctionDefinition ...  FunctionDefinition

        One FunctionDefintion is as follows:

          id(id, id, id, ..., id) {

          }
     */
    pub fn function_definitions(&mut self) -> Vec<AstFuncDefNode> {
        let mut funcs = Vec::new();
        // traverse each function defintion
        while self.cur_token.kind == TK_ID {
            funcs.push(self.function_definition());
        }
        // Like the C version, the last parsed function stays the "current function"
        // (its symbol table is used when emitting global declarations).
        self.cur_func = funcs.last().map(|f: &AstFuncDefNode| AstFuncDefNode {
            func_body: None,
            ..f.clone()
        });
        funcs
    }

    fn output_frame_info(&mut self) {
        let func = self.cur_func.clone().expect("current function");
        emit_comments!(self, "\n");
        emit_comments!(self, "# Table of Function Parameters");
        emit_comments!(self, "# ----------------------------");
        emit_comments!(self, "# {:>12}        {}", "AccessName", "Name");
        emit_comments!(self, "# ----------------------------");
        for p in &func.paras {
            let a = self.get_node_name_in_assembly(Some(p));
            emit_comments!(self, "# {:>12}        {}", a, get_node_name_in_ir(Some(p)));
        }
        emit_comments!(self, "# ----------------------------");
        emit_comments!(self, "\n");

        emit_comments!(self, "# Table of Local Variables");
        emit_comments!(self, "# ----------------------------");
        emit_comments!(self, "# {:>12}        {}", "AccessName", "Name");
        emit_comments!(self, "# ----------------------------");
        emit_comments!(self, "#");
        for v in &func.local_vars {
            let a = self.get_node_name_in_assembly(Some(v));
            emit_comments!(self, "# {:>12}        {}", a, get_node_name_in_ir(Some(v)));
        }
        emit_comments!(self, "# ----------------------------");
        emit_comments!(self, "\n");
    }

    /*
        Generate x86_64 assembly code for function definitions.
     */
    pub fn emit_func_def_nodes(&mut self, funcs: Vec<AstFuncDefNode>) {
        for mut func in funcs {
            let body = func.func_body.take();
            /*********************************
             The following 'para_names' is used to save the parameter names in a function defintion.

             e.g.,
              "argc,argv,env" in main(argc,argv,env)
            **********************************/
            let para_names = func
                .paras
                .iter()
                .map(|p| get_node_name_in_ir(Some(p)))
                .collect::<Vec<_>>()
                .join(",");
            emit_comments!(
                self,
                "\n\n\n\n\n# *****************************  {}({})  *****************************",
                func.value.name,
                para_names
            );
            emit_comments!(self, "# Code Section");

            /*********************************
              .text
              .globl	funcName
              funcName:
             **********************************/
            emit_label!(self, ".text");
            emit_label!(self, ".globl {}", func.value.name);
            emit_label!(self, "{}:", func.value.name);
            self.emit_prologue(&func);
            let para_cnt = func.paras.len();
            self.cur_func = Some(func);
            self.output_frame_info();
            /****************************************************************************************
             Simple policy:
                Save the contents of the six register onto the call stack.
                Take a look at the comments for OFFSET_OF_PARAMETER_7.

                It is a simple policy, but not performant.
                We have to reload these arguments from stack when they are needed (not performant).
             ****************************************************************************************/
            emit_comments!(self, "# Simple policy for saving arguments passed in registers");
            for (i, reg) in X64_ARG_REGS.iter().enumerate().take(para_cnt) {
                emit_assembly!(self, "movq %{}, {}(%rbp)", reg, -(i as i32 + 1) * CPU_WORD_SIZE_IN_BYTES);
            }
            emit_comments!(self, "\n");
            self.emit_statement_node(body.as_deref());
            self.emit_epilogue();
        }
    }
}
