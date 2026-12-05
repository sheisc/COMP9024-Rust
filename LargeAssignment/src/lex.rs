//! Lexical analysis: recognising tokens (words) in the input file.

use crate::error::error;
use std::io::{BufReader, Bytes, Read};

/// Max length of an identifier (e.g., a function or variable name)
pub const MAX_ID_LEN: usize = 127;

/// End of file
pub const SCC_EOF: i32 = -1;

/// Token value
#[derive(Clone, Debug, Default)]
pub struct Value {
    /// name for id, e.g, "year"
    pub name: String,
    /// value of an integer, e.g., 2024
    pub num_val: i64,
}

/*
    Different token kinds (the C version defines them in tokens.txt via the
    TOKEN(kind, name) X-macro). The macro below plays the same role: it
    generates the TokenKind enum, the table of token names and a table of all
    kinds (in declaration order).
 */
macro_rules! tokens {
    ($($kind:ident => $name:expr,)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms, dead_code)]
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
        pub enum TokenKind {
            #[default]
            $($kind,)*
        }
        static TOKEN_NAMES: &[&str] = &[$($name,)*];
        static ALL_KINDS: &[TokenKind] = &[$(TokenKind::$kind,)*];
    };
}

tokens! {
    // TK_NA,  Not Available, just place-holder
    TK_NA => "",
    TK_ADD => "+",
    TK_SUB => "-",
    TK_MUL => "*",
    TK_DIV => "/",
    TK_ID => "id",
    TK_COMMA => ",",
    TK_NUM => "num",
    TK_INT => "long",
    TK_LPAREN => "(",
    TK_RPAREN => ")",
    TK_LBRACKET => "[",
    TK_RBRACKET => "]",
    TK_EOF => "EOF",
    TK_LBRACE => "{",
    TK_RBRACE => "}",
    TK_ASSIGN => "=",
    TK_SEMICOLON => ";",
    TK_IF => "if",
    TK_ELSE => "else",
    TK_WHILE => "while",
    TK_RETURN => "return",
    TK_DO => "do",
    // In fact, we need to define AstNodeKind for AstNode, not TokenKind here.
    // But to keep it simple, we do use TokenKind for AstNode->op.
    TK_ARRAY => "[]",
    TK_FUNCTION => "()",
    TK_POINTER => "*",
    TK_COMPOUND => "{}",
    TK_GLOBAL_DECL_STMT => "globalDeclStmt",
    TK_LOCAL_DECL_STMT => "localDeclStmt",
    TK_LABEL => "label",
    TK_INPUT => "input",
    TK_OUTPUT => "output",
    TK_GLOBAL_DECL_STMTS => "globalDeclStmts",
    TK_CALL => "call",
    TK_FUNC => "func",
}

pub use TokenKind::*;

/// A token is like an English word.
/// But a token = (token kind, token value)
/// For example, 300 and 400 are of the same token kind (i.e., TK_NUM),
/// but with different values.
#[derive(Clone, Debug, Default)]
pub struct Token {
    pub kind: TokenKind,
    pub value: Value,
}

// FIXME: consistency with the token table above
static KEYWORDS: &[(TokenKind, &str)] = &[
    (TK_INT, "long"),
    (TK_IF, "if"),
    (TK_ELSE, "else"),
    (TK_WHILE, "while"),
    (TK_INPUT, "input"),
    (TK_OUTPUT, "output"),
    (TK_RETURN, "return"),
    (TK_DO, "do"),
];

/// Get the token name of a token kind
pub fn get_token_name(tk: TokenKind) -> &'static str {
    TOKEN_NAMES[tk as usize]
}

/// A structure for describing the input/output file information.
#[derive(Default)]
pub struct SccIoFileInfo {
    /// e.g., "./tests/Factorial.scc"
    pub input_file_name: String,
    /// current line in the open source file (e.g., "./tests/Factorial.scc")
    pub cur_line: i32,
}

/// The scanner.
pub struct Lexer {
    pub io: SccIoFileInfo,
    cur_char: i32,
    src: Option<Bytes<BufReader<Box<dyn Read>>>>,
}

/*
  If @id is a keyword in scc (see KEYWORDS)
    return its kind (such as TK_INT, TK_IF, TK_WHILE, ...)
  else
    @id is a TK_ID.
 */
fn get_keyword_kind(id: &str) -> TokenKind {
    KEYWORDS
        .iter()
        .find(|(_, name)| *name == id)
        .map(|(k, _)| *k)
        .unwrap_or(TK_ID)
}

// Test whether ch is a white space character
fn is_white_space(ch: i32) -> bool {
    ch == b' ' as i32 || ch == b'\t' as i32 || ch == b'\n' as i32 || ch == b'\r' as i32
}

fn is_alpha(ch: i32) -> bool {
    (0..=255).contains(&ch) && (ch as u8).is_ascii_alphabetic()
}

fn is_digit(ch: i32) -> bool {
    (0..=255).contains(&ch) && (ch as u8).is_ascii_digit()
}

fn is_alnum(ch: i32) -> bool {
    is_alpha(ch) || is_digit(ch)
}

// Get the token kind for a single character such as '+', '-' , ...
fn get_token_kind_of_char(ch: i32) -> TokenKind {
    for (i, name) in TOKEN_NAMES.iter().enumerate() {
        if name.len() == 1 && name.as_bytes()[0] as i32 == ch {
            return ALL_KINDS[i];
        }
    }
    TK_NA
}

impl Lexer {
    /// Init our scanner. Without a source, every read returns SCC_EOF
    /// (like defaultNextChar() in the C version).
    pub fn new(src: Option<Box<dyn Read>>, input_file_name: &str) -> Self {
        Lexer {
            io: SccIoFileInfo {
                input_file_name: input_file_name.to_string(),
                cur_line: 1,
            },
            cur_char: b' ' as i32,
            src: src.map(|r| BufReader::new(r).bytes()),
        }
    }

    fn next_char(&mut self) -> i32 {
        match self.src.as_mut().and_then(|b| b.next()) {
            Some(Ok(c)) => c as i32,
            _ => SCC_EOF,
        }
    }

    /// Get a token (like an English word, but a token consists of a kind and a value.)
    pub fn get_token(&mut self) -> Token {
        let mut token = Token::default();
        loop {
            // skip white space
            while is_white_space(self.cur_char) {
                if self.cur_char == b'\n' as i32 {
                    self.io.cur_line += 1;
                }
                self.cur_char = self.next_char();
            }
            if self.cur_char == SCC_EOF {
                token.kind = TK_EOF;
            } else if is_alpha(self.cur_char) || self.cur_char == b'_' as i32 {
                // id or keyword
                let mut len = 0;
                loop {
                    token.value.name.push(self.cur_char as u8 as char);
                    self.cur_char = self.next_char();
                    len += 1;
                    if !((is_alnum(self.cur_char) || self.cur_char == b'_' as i32)
                        && len < MAX_ID_LEN)
                    {
                        break;
                    }
                }
                // check whether it is a keyword or not
                token.kind = get_keyword_kind(&token.value.name);
            } else if is_digit(self.cur_char) {
                // number
                // FIXME:
                //  checking integer overflow;
                //  no "unary plus or minus" yet;
                //  decimal only.
                let mut num_val: i64 = 0;
                token.kind = TK_NUM;
                loop {
                    num_val = num_val
                        .wrapping_mul(10)
                        .wrapping_add((self.cur_char - b'0' as i32) as i64);
                    self.cur_char = self.next_char();
                    if !is_digit(self.cur_char) {
                        break;
                    }
                }
                token.value.num_val = num_val;
                let mut s = num_val.to_string();
                s.truncate(MAX_ID_LEN - 1);
                token.value.name = s;
            } else {
                // '+','-','*','/',...
                token.kind = get_token_kind_of_char(self.cur_char);
                if token.kind != TK_NA {
                    token.value.name.push(self.cur_char as u8 as char);
                    self.cur_char = self.next_char();
                    // It is a line comment "//" when two '/' found.
                    if token.kind == TK_DIV && self.cur_char == b'/' as i32 {
                        // skip the comments between "//" and '\n'
                        // (also stop at EOF; the C version would loop forever there)
                        loop {
                            self.cur_char = self.next_char();
                            if self.cur_char == b'\n' as i32 || self.cur_char == SCC_EOF {
                                break;
                            }
                        }
                        token = Token::default();
                        continue;
                    }
                } else {
                    let c = self.cur_char as u8;
                    let mut msg = b"Out of scc's alphabet: char '".to_vec();
                    msg.push(c);
                    msg.extend_from_slice(format!("' or '0x{:x}'", self.cur_char).as_bytes());
                    error(&self.io, file!(), line!(), &msg);
                }
            }
            return token;
        }
    }
}
