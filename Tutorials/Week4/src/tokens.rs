/*
    Different token kinds are defined here, in one place (like tokens.txt in the C version).

    In C, the X-macro TOKEN(kind, name) is expanded twice (once for the enum TokenKind,
    once for the array tokenNames). In Rust, the declarative macro `tokens!` below
    generates both the enum and the name table from a single list.
 */
macro_rules! tokens {
    ($($kind:ident => $name:expr),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum TokenKind { $($kind),* }

        pub static TOKEN_NAMES: &[&str] = &[$($name),*];
        pub static TOKEN_KINDS: &[TokenKind] = &[$(TokenKind::$kind),*];
    };
}

//  Token Kind, Token Name
tokens! {
    // TK_NA,  Not Available, just place-holder
    TK_NA => "NotAvailable",
    TK_ADD => "+",
    TK_SUB => "-",
    TK_MUL => "*",
    TK_DIV => "/",
    // number
    TK_NUM => "num",
    // open/left parenthesis
    TK_LPAREN => "(",
    // close/right parenthesis
    TK_RPAREN => ")",
    // end of file
    TK_EOF => "EOF",
}
