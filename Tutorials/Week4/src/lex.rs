use crate::error::error;
pub use crate::tokens::TokenKind;
use crate::tokens::{TOKEN_KINDS, TOKEN_NAMES};

// token value
#[derive(Clone, Debug, Default)]
pub struct Value {
    // e.g, "year", "t0", "t1", "+", "-", "*", "/", "(", ")", ...
    pub name: String,
    // value of an integer, e.g., 2024
    pub num_val: i64,
}

// A token is like an English word.
// But a token = (token kind, token value)
// For example, 300 and 400 are of the same token kind (i.e., TK_NUM),
// but with different values.
#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub value: Value,
}

// A "function pointer" type for reading the next char (None means end of file)
pub type NextCharFunc = Box<dyn FnMut() -> Option<u8>>;

pub struct Lexer {
    cur_char: Option<u8>,
    next_char: NextCharFunc,
    // the current token (a global variable `curToken` in the C version)
    pub cur_token: Token,
}

// Test whether ch is a white space character
fn is_white_space(ch: Option<u8>) -> bool {
    matches!(ch, Some(b' ' | b'\t' | b'\n' | b'\r'))
}

// Get the token kind for a single character such as '+', '-' , '*', '/'
// See tokens.rs and the macro tokens!
fn get_token_kind_of_char(ch: u8) -> TokenKind {
    for (i, name) in TOKEN_NAMES.iter().enumerate() {
        if name.len() == 1 && name.as_bytes()[0] == ch {
            return TOKEN_KINDS[i];
        }
    }
    TokenKind::TK_NA
}

// Get the token name of a token kind
pub fn get_token_name(tk: TokenKind) -> &'static str {
    TOKEN_NAMES[tk as usize]
}

impl Lexer {
    // Init our scanner
    pub fn new(next: NextCharFunc) -> Self {
        Lexer {
            cur_char: Some(b' '),
            next_char: next,
            cur_token: Token { kind: TokenKind::TK_NA, value: Value::default() },
        }
    }

    // Read the next token from the input and save it in cur_token (NEXT_TOKEN in C).
    pub fn next_token(&mut self) {
        self.cur_token = self.get_token();
    }

    pub fn expect(&mut self, tk: TokenKind) {
        if self.cur_token.kind == tk {
            self.next_token();
        } else {
            error!("\"{}\" expected", get_token_name(tk));
        }
    }

    // Get a token (like an English word, but a token consists of a kind and a value.)
    pub fn get_token(&mut self) -> Token {
        let mut token = Token { kind: TokenKind::TK_NA, value: Value::default() };

        // skip white space
        while is_white_space(self.cur_char) {
            self.cur_char = (self.next_char)();
        }

        match self.cur_char {
            None => {
                // end of file
                token.kind = TokenKind::TK_EOF;
            }
            Some(c) if c.is_ascii_digit() => {
                // number
                // FIXME: checking integer overflow (wrapping arithmetic used here)
                let mut num_val: i64 = 0;
                token.kind = TokenKind::TK_NUM;
                while let Some(d) = self.cur_char.filter(|c| c.is_ascii_digit()) {
                    num_val = num_val.wrapping_mul(10).wrapping_add((d - b'0') as i64);
                    self.cur_char = (self.next_char)();
                }
                token.value.num_val = num_val;
                token.value.name = num_val.to_string();
            }
            Some(c) => {
                // '+','-','*','/'
                token.kind = get_token_kind_of_char(c);
                if token.kind != TokenKind::TK_NA {
                    token.value.name.push(c as char);
                    self.cur_char = (self.next_char)();
                } else {
                    error!("Out of our alphabet: char '{}' or '0x{:x}'", c as char, c);
                }
            }
        }
        token
    }
}
