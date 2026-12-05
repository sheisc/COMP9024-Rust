//! Statements in SCC:  if, while, do-while, output(id), input(id), return, ...

use crate::emit::*;
use crate::expr::*;
use crate::lex::*;
use crate::Scc;

/*
    AST node for different statements.
    We use the field op to distinguish different statements.
 */
#[derive(Clone, Debug, Default)]
pub struct AstStmtNode {
    /// The kind of a statement.
    /// To keep it simple, we reuse the TokenKind defined in lex.rs.
    pub op: TokenKind,
    /*
    1. Used in IfStatement and WhileStatement for labels
        See the comments for if_statement().
    2. Other statements might use these fields for other purposes.
        see expression_statement()
    */
    pub kids: [Option<Box<AstExprNode>>; 2],
    /*
    1. See if_statement()
          if (expr)
            thenStmt
          else
            elseStmt

          nextStmt
     2. Other statements might reuse part of these fields.
        For example, WhileStatement only uses expr and then_stmt.
    */
    pub expr: Option<Box<AstExprNode>>,
    pub then_stmt: Option<Box<AstStmtNode>>,
    pub else_stmt: Option<Box<AstStmtNode>>,
    /// The list of statements in a CompoundStatement / GlobalDeclStatements.
    /// (The C version links them through a 'next' pointer.)
    pub list: Vec<AstStmtNode>,
}

fn is_prefix_of_decl(tk: TokenKind) -> bool {
    tk == TK_INT
}

// The first token of a statement
const PREFIX_OF_STMT: [TokenKind; 9] = [
    TK_ID, TK_IF, TK_WHILE, TK_LBRACE, TK_INT, TK_INPUT, TK_OUTPUT, TK_RETURN, TK_DO,
];

// Test whether the token tk can be the first token of a statement in scc.
fn is_prefix_of_statement(tk: TokenKind) -> bool {
    PREFIX_OF_STMT.contains(&tk)
}

pub fn create_stmt_node(op: TokenKind) -> Box<AstStmtNode> {
    Box::new(AstStmtNode { op, ..Default::default() })
}

fn label(node: &Option<Box<AstExprNode>>) -> &str {
    &node.as_ref().expect("label expected").value.name
}

impl Scc {
    fn new_label(&mut self) -> i32 {
        let n = self.label_no;
        self.label_no += 1;
        n
    }

    fn create_label_node(&mut self) -> Box<AstExprNode> {
        let n = self.new_label();
        let value = Value { name: format!("Label_{}", n), num_val: 0 };
        create_ast_expr_node(TK_LABEL, &value, None, None)
    }

    /*
      GlobalDeclStatement:
          Declaration ;
     */
    fn global_decl_statement(&mut self) -> AstStmtNode {
        if is_prefix_of_decl(self.cur_token.kind) {
            // declaration ;
            let mut decl = create_stmt_node(TK_GLOBAL_DECL_STMT);
            decl.expr = Some(self.declaration());
            expect!(self, TK_SEMICOLON);
            *decl
        } else {
            self.error(file!(), line!(), "'long' expected");
        }
    }

    /*
        GlobalDeclStatements:
            GlobalDeclStatement  GlobalDeclStatement  ...  GlobalDeclStatement
     */
    pub fn global_decl_statements(&mut self) -> Box<AstStmtNode> {
        let mut decls = create_stmt_node(TK_GLOBAL_DECL_STMTS);
        while is_prefix_of_decl(self.cur_token.kind) {
            let d = self.global_decl_statement();
            decls.list.push(d);
        }
        decls
    }

    // Save the local declaration in current function definition (i.e., self.cur_func)
    fn handle_one_local_decl(&mut self, node: &AstExprNode) {
        if node.op == TK_ID {
            /**********************************************************
                FIXME:
                    need to check whether there are redefinitions of local variables
             **********************************************************/
            // minus offset for local variables
            let offset = self.alloc_frame_offset();
            let func = self.cur_func.as_mut().expect("no current function");
            func.local_vars.push(AstExprNode {
                op: TK_ID,
                value: node.value.clone(),
                offset,
                ..Default::default()
            });
        }
    }

    /*
        ExpressionStatement:
              ID = Expression;
              ID (Expression, Expression, ..., Expression);
              Declaration;
     */
    fn expression_statement(&mut self) -> Box<AstStmtNode> {
        if self.cur_token.kind == TK_ID {
            let saved_token = self.cur_token.clone();
            self.next_token();
            let res_stmt = if self.cur_token.kind == TK_ASSIGN {
                //	id = expression;
                let mut assign = create_stmt_node(TK_ASSIGN);
                assign.kids[0] = Some(create_ast_expr_node(TK_ID, &saved_token.value, None, None));
                self.next_token();
                assign.expr = Some(self.expression());
                assign
            } else if self.cur_token.kind == TK_LPAREN {
                // FUNCTION CALL
                // id (expr, expr, ...)
                let mut call = create_stmt_node(TK_CALL);
                call.expr = Some(self.function_call_expression(saved_token));
                call
            } else {
                self.error(file!(), line!(), "'=' expected");
            };
            expect!(self, TK_SEMICOLON);
            res_stmt
        } else if is_prefix_of_decl(self.cur_token.kind) {
            // allow local variables:  long var;
            let mut decl = create_stmt_node(TK_LOCAL_DECL_STMT);
            let e = self.declaration();
            expect!(self, TK_SEMICOLON);
            self.handle_one_local_decl(&e);
            decl.expr = Some(e);
            decl
        } else {
            self.error(file!(), line!(), "'id' or 'long' expected");
        }
    }

    /**************************************************
        IfStatement:
           if (Expression) Statement
           if (Expression) Statement else Statement

        Semantics:

           (1)  if(Expression) Statement_1 else Statement_2

                   if(!Expression)
                       goto label_false

                   Statement_1
                   goto label_next

           label_false:  //  this label is saved in IfStatement.kids[0]
                   Statement_2

           label_next:   //  this label is saved in IfStatement.kids[1]
                   ...

           (2)  if(Expression) Statement

                   if(!Expression)
                       goto label_next
                   Statement
           label_next:   // this label is saved in IfStatement.kids[0]
                   ...
     **************************************************/
    fn if_statement(&mut self) -> Option<Box<AstStmtNode>> {
        let mut if_stmt = create_stmt_node(TK_IF);
        expect!(self, TK_IF);
        expect!(self, TK_LPAREN);
        if_stmt.expr = Some(self.expression());
        expect!(self, TK_RPAREN);

        if_stmt.then_stmt = self.statement();
        if_stmt.kids[0] = Some(self.create_label_node());
        if self.cur_token.kind == TK_ELSE {
            self.next_token();
            if_stmt.else_stmt = self.statement();
            // label for the statement after if-statement
            if_stmt.kids[1] = Some(self.create_label_node());
        }
        Some(if_stmt)
    }

    /**********************************************
        WhileStatement:
            while (Expression) Statement

        Semantics:

              label_begin:         // saved in WhileStatement.kids[0]

                    if(!Expression)
                        goto	label_next

                    Statement

                    goto label_begin

              label_next:         //  saved in WhileStatement.kids[1]
                    ...
     **********************************************/
    fn while_statement(&mut self) -> Option<Box<AstStmtNode>> {
        let mut while_stmt = create_stmt_node(TK_WHILE);
        while_stmt.kids[0] = Some(self.create_label_node());
        expect!(self, TK_WHILE);
        expect!(self, TK_LPAREN);
        while_stmt.expr = Some(self.expression());
        expect!(self, TK_RPAREN);
        while_stmt.then_stmt = self.statement();
        // label for the statement after while
        while_stmt.kids[1] = Some(self.create_label_node());
        Some(while_stmt)
    }

    /**********************************************
        DoWhileStatement:
              do Statement while (Expression);

        Semantics:
             label_begin:     // saved in DoWhileStatement.kids[0]

                 Statement

                 if(Expression)
                     goto label_begin

             label_next:     //  saved in DoWhileStatement.kids[1]
                 ....
     **********************************************/
    fn do_while_statement(&mut self) -> Option<Box<AstStmtNode>> {
        #[allow(unused_mut)]
        let mut do_while_stmt: Option<Box<AstStmtNode>> = None;

        /*
          Create a sub-tree for the do-while statement.
          It is similar with the code in while_statement().

          Q11. call create_stmt_node(TK_DO) to create an AST node and save it in do_while_stmt
          Q12. call expect!() to match TK_DO in the input file
          Q13. call self.create_label_node() to create an AST node for label_begin, and save it in kids[0]
          Q14. call self.statement() to create an AST node for the Statement, and save it in then_stmt
          Q15. call expect!() to match TK_WHILE in the input file
          Q16. call expect!() to match TK_LPAREN in the input file
          Q17. call self.expression() to create an AST node for the Expression in do-while, and save it in expr.
          Q18. call expect!() to match TK_RPAREN in the input file
          Q19. call expect!() to match TK_SEMICOLON in the input file
          Q20. call self.create_label_node() to create an AST node for label_next, and save it in kids[1]
         */
        ////////////////////////////////////////////////////////////////////////////////////
        //
        //    Please read the above comments first and then complete the following code (Q11-Q20).
        //
        ////////////////////////////////////////////////////////////////////////////////////

        // Q11. ___________________
        // Q12. ___________________
        // Q13. ___________________
        // Q14. ___________________
        // Q15. ___________________
        // Q16. ___________________
        // Q17. ___________________
        // Q18. ___________________
        // Q19. ___________________
        // Q20. ___________________

        do_while_stmt
    }

    /*
        CompoundStatement:
            {Statement  Statement   ...  Statement}

        Semantics:
            The list of statements is saved in CompoundStatement.list.
     */
    pub fn compound_statement(&mut self) -> Option<Box<AstStmtNode>> {
        let mut com_stmt = create_stmt_node(TK_COMPOUND);
        expect!(self, TK_LBRACE);
        while is_prefix_of_statement(self.cur_token.kind) {
            // The C version crashes (NULL dereference) here if a statement
            // parser returns NULL, e.g. when DoWhileStatement() is incomplete.
            let s = self
                .statement()
                .expect("Statement() returned NULL (complete Q11-Q20 in do_while_statement())");
            com_stmt.list.push(*s);
        }
        expect!(self, TK_RBRACE);
        Some(com_stmt)
    }

    /*
        IOStatement:

            output(ID);
            input(ID);
     */
    fn io_statement(&mut self, tk: TokenKind) -> Option<Box<AstStmtNode>> {
        let mut io_stmt = create_stmt_node(tk);
        expect!(self, tk);
        expect!(self, TK_LPAREN);
        if self.cur_token.kind == TK_ID {
            io_stmt.expr = Some(create_ast_expr_node(TK_ID, &self.cur_token.value, None, None));
            self.next_token();
        } else {
            self.error(file!(), line!(), "'id' expected");
        }
        expect!(self, TK_RPAREN);
        expect!(self, TK_SEMICOLON);
        Some(io_stmt)
    }

    /*
        ReturnStatement:
            return Expresion;
     */
    fn return_statement(&mut self) -> Option<Box<AstStmtNode>> {
        let mut return_stmt = create_stmt_node(TK_RETURN);
        expect!(self, TK_RETURN);
        return_stmt.expr = Some(self.expression());
        // FIXME: allocate a temporary for the return value
        expect!(self, TK_SEMICOLON);
        Some(return_stmt)
    }

    /*
        Statement:
              IfStatement
              WhileStatement
              DoWhileStatement
              CompoundStatement
              ExpressionStatement
              IOStatement
              ReturnStatement
     */
    pub fn statement(&mut self) -> Option<Box<AstStmtNode>> {
        match self.cur_token.kind {
            TK_IF => self.if_statement(),
            TK_WHILE => self.while_statement(),
            TK_DO => self.do_while_statement(),
            TK_LBRACE => self.compound_statement(),
            TK_ID | TK_INT => Some(self.expression_statement()),
            TK_INPUT | TK_OUTPUT => self.io_statement(self.cur_token.kind),
            TK_RETURN => self.return_statement(),
            _ => unreachable!(),
        }
    }

    /*
        Generate assembly code for a statement
     */
    pub fn emit_statement_node(&mut self, stmt: Option<&AstStmtNode>) {
        let Some(stmt) = stmt else {
            return;
        };
        let expr = stmt.expr.as_deref();
        let ir = get_node_name_in_ir(expr);
        match stmt.op {
            TK_IF => {
                /*****************************************************
                         Refer to comments for if_statement()
                 ******************************************************/
                if stmt.kids[0].is_some() && stmt.kids[1].is_some() {
                    let (l0, l1) = (label(&stmt.kids[0]), label(&stmt.kids[1]));
                    self.emit_ast_expr_node(expr);
                    emit_comments!(self, "\n");
                    emit_ir!(self, "# start of if({}) {{}} else {{}}", ir);
                    emit_ir!(self, "# if(!{}) goto {}", ir, l0);
                    let a = self.get_node_name_in_assembly(expr);
                    emit_assembly!(self, "cmpq $0, {}", a);
                    emit_assembly!(self, "je {}", l0);
                    self.emit_statement_node(stmt.then_stmt.as_deref());
                    emit_ir!(self, "# goto {}", l1);
                    emit_assembly!(self, "jmp {}", l1);
                    emit_comments!(self, "\n");
                    emit_ir!(self, "# else");
                    emit_label!(self, "{}:", l0);
                    self.emit_statement_node(stmt.else_stmt.as_deref());
                    emit_ir!(self, "# end of if({}) {{}} else {{}}", ir);
                    emit_label!(self, "{}:", l1);
                } else {
                    let l0 = label(&stmt.kids[0]);
                    emit_comments!(self, "\n");
                    emit_ir!(self, "# start of if({}) {{}}", ir);
                    emit_ir!(self, "# if(!{}) goto {}", ir, l0);
                    self.emit_ast_expr_node(expr);
                    let a = self.get_node_name_in_assembly(expr);
                    emit_assembly!(self, "cmpq $0, {}", a);
                    emit_assembly!(self, "je {}", l0);
                    self.emit_statement_node(stmt.then_stmt.as_deref());
                    emit_ir!(self, "# end of if({}) {{}}", ir);
                    emit_label!(self, "{}:", l0);
                }
            }
            TK_DO => {
                /*****************************************************
                        Refer to comments for do_while_statement()
                 *****************************************************/
                let (l0, l1) = (label(&stmt.kids[0]), label(&stmt.kids[1]));
                emit_comments!(self, "\n");
                emit_ir!(self, "# start of do {{}} while ({});", ir);
                emit_label!(self, "{}:", l0);
                self.emit_statement_node(stmt.then_stmt.as_deref());
                self.emit_ast_expr_node(expr);
                emit_comments!(self, "\n");
                emit_ir!(self, "# if({}) goto {}", ir, l0);
                let a = self.get_node_name_in_assembly(expr);
                emit_assembly!(self, "cmpq $0, {}", a);
                emit_assembly!(self, "jne {}", l0);
                emit_comments!(self, "\n");
                emit_ir!(self, "# end of do {{}} while({})", ir);
                emit_label!(self, "{}:", l1);
            }
            TK_WHILE => {
                /*****************************************************
                    Refer to comments for while_statement()
                 ******************************************************/
                let (l0, l1) = (label(&stmt.kids[0]), label(&stmt.kids[1]));
                emit_comments!(self, "\n");
                emit_ir!(self, "# start of while ({}) {{}}", ir);
                emit_label!(self, "{}:", l0);
                self.emit_ast_expr_node(expr);
                emit_ir!(self, "# if(!{}) goto {}", ir, l1);
                let a = self.get_node_name_in_assembly(expr);
                emit_assembly!(self, "cmpq $0, {}", a);
                emit_assembly!(self, "je {}", l1);
                emit_comments!(self, "\n");
                self.emit_statement_node(stmt.then_stmt.as_deref());
                emit_comments!(self, "\n");
                emit_ir!(self, "# goto {}", l0);
                emit_assembly!(self, "jmp {}", l0);
                emit_comments!(self, "\n");
                emit_ir!(self, "# end of while({}) do {{}}", ir);
                emit_label!(self, "{}:", l1);
            }
            TK_COMPOUND => {
                /*****************************************************
                    {Statement Statement ... Statement}
                 ******************************************************/
                for s in &stmt.list {
                    self.emit_statement_node(Some(s));
                }
            }
            TK_GLOBAL_DECL_STMTS => {
                // global variables
                for s in &stmt.list {
                    self.emit_global_declaration_node(s.expr.as_deref());
                }
            }
            TK_ASSIGN => {
                // id = expression;
                self.emit_ast_expr_node(expr);
                if stmt.kids[0].is_some() && expr.is_some() {
                    let lhs = stmt.kids[0].as_deref();
                    emit_ir!(self, "# {} = {};", get_node_name_in_ir(lhs), ir);
                    let a = self.get_node_name_in_assembly(expr);
                    emit_assembly!(self, "movq {}, %rax", a);
                    let a = self.get_node_name_in_assembly(lhs);
                    emit_assembly!(self, "movq %rax, {}", a);
                }
            }
            TK_INPUT => {
                // input(id);
                /****************************************************
                  Example:

                    leaq .input_fmtstr, %rdi
                    leaq a, %rsi
                    movq $0, %rax
                    call scanf
                 *****************************************************/
                emit_ir!(self, "# input({});", ir);
                emit_assembly!(self, "leaq {}, %rdi", INPUT_FORMAT_STR_NAME);
                let a = self.get_node_name_in_assembly(expr);
                emit_assembly!(self, "leaq {}, %rsi", a);
                emit_assembly!(self, "movq $0, %rax");
                emit_assembly!(self, "call scanf");
            }
            TK_OUTPUT => {
                // output(id);
                /*****************************************************
                 Example:

                    leaq .output_fmtstr, %rdi
                    movq a, %rsi
                    movq $0, %rax      // No floating point numbers in SCC
                    call printf
                 *****************************************************/
                emit_ir!(self, "# output({});", ir);
                emit_assembly!(self, "leaq {}, %rdi", OUTPUT_FORMAT_STR_NAME);
                let a = self.get_node_name_in_assembly(expr);
                emit_assembly!(self, "movq {}, %rsi", a);
                emit_assembly!(self, "movq $0, %rax");
                emit_assembly!(self, "call printf");
            }
            TK_CALL => {
                // function call:  f(expr, expr, ...);
                /*****************************************************
                 Refer to
                      function_call_expression() in expr.rs
                      expression_statement() in stmt.rs
                *****************************************************/
                self.emit_ast_expr_node(expr);
            }
            TK_RETURN => {
                // return expression;
                self.emit_ast_expr_node(expr);
                emit_ir!(self, "# return {};", ir);
                emit_comments!(self, "# Save current function's return value {} in register rax", ir);
                let a = self.get_node_name_in_assembly(expr);
                emit_assembly!(self, "movq {}, %rax", a);
            }
            _ => {}
        }
    }
}
