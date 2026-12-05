/*************************************************************
        Declaration
                long id;

 *************************************************************/
use crate::emit::*;
use crate::expr::*;
use crate::lex::*;
use crate::Scc;

impl Scc {
    /*
        Declaration:
          long id;

        To declare a global variable or a local variable.
     */
    pub fn declaration(&mut self) -> Box<AstExprNode> {
        expect!(self, TK_INT);
        if self.cur_token.kind == TK_ID {
            // FIXME: the default type is integer
            let dec = create_ast_expr_node(TK_ID, &self.cur_token.value, None, None);
            self.next_token();
            dec
        } else {
            expect!(self, TK_ID);
            unreachable!()
        }
    }

    fn output_global_var_info(&mut self, global_var: &AstExprNode) {
        emit_comments!(self, "\n");
        emit_comments!(self, "# ----------------------------");
        emit_comments!(self, "# {:>12}        {}", "AccessName", "Global Var");
        emit_comments!(self, "# ----------------------------");
        let acc = self.get_node_name_in_assembly(Some(global_var));
        emit_comments!(self, "# {:>12}        {}", acc, get_node_name_in_ir(Some(global_var)));
        emit_comments!(self, "# ----------------------------");
        emit_comments!(self, "\n");
    }

    /*
        Generate assembly code for a global variable (only supporting long integers).

        Put it in the data section (global area) in the assembly file.

        Example:
            long year;

        Assembly:

        .data
          .comm	year, 8

        ------------------------------------------------------------------------------

        .comm
                Declares a common memory area for data that is not initialized.
                For a global variable.
        .lcomm
                Declares a local common memory area for data that is not initialized.
                For a static variable.
        Syntax

        .comm symbol, length
     */
    pub fn emit_global_declaration_node(&mut self, node: Option<&AstExprNode>) {
        if let Some(node) = node {
            if node.op == TK_ID {
                self.output_global_var_info(node);
                let acc = self.get_node_name_in_assembly(Some(node));
                emit_assembly!(self, ".comm\t{}, {}", acc, CPU_WORD_SIZE_IN_BYTES);
            }
        }
    }
}
