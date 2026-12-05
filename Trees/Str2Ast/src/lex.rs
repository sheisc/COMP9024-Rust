use crate::error::error;

/*
    In C, an Enum/Enumeration is a custom data type where users can assign names
    to constant integers. In Rust, an enum is much more powerful, but here we use
    it like the C version (see tokens.txt in the C project).

    Token Kind, Token Name
 */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    // Not Available, just a place-holder
    Na,
    Add,
    Sub,
    Mul,
    Div,
    // number
    Num,
    // open/left parenthesis
    LParen,
    // close/right parenthesis
    RParen,
    // end of file
    Eof,
}

// All token kinds, in the same order as their names in TOKEN_NAMES
const TOKEN_KINDS: [TokenKind; 9] = [
    TokenKind::Na,
    TokenKind::Add,
    TokenKind::Sub,
    TokenKind::Mul,
    TokenKind::Div,
    TokenKind::Num,
    TokenKind::LParen,
    TokenKind::RParen,
    TokenKind::Eof,
];

const TOKEN_NAMES: [&str; 9] = ["NotAvailable", "+", "-", "*", "/", "num", "(", ")", "EOF"];

// Max length of an identifier (e.g., a function or variable name)
pub const MAX_ID_LEN: usize = 127;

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
// For example, 300 and 400 are of the same token kind (i.e., TokenKind::Num),
// but with different values.
#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub value: Value,
}

// Get the token name of a token kind
pub fn get_token_name(tk: TokenKind) -> &'static str {
    TOKEN_NAMES[tk as usize]
}

// Get the token kind for a single character such as '+', '-' , '*', '/'
fn get_token_kind_of_char(ch: u8) -> TokenKind {
    for (i, name) in TOKEN_NAMES.iter().enumerate() {
        if name.len() == 1 && name.as_bytes()[0] == ch {
            return TOKEN_KINDS[i];
        }
    }
    TokenKind::Na
}

// Test whether ch is a white space character
fn is_white_space(ch: Option<u8>) -> bool {
    matches!(ch, Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'\r'))
}

/// The scanner. `next_char` returns None at the end of file (EOF in C).
pub struct Lexer {
    cur_char: Option<u8>,
    next_char: Box<dyn FnMut() -> Option<u8>>,
    // the current token (curToken in C)
    pub cur_token: Token,
}

impl Lexer {
    // Init our scanner
    pub fn new(next_char: Box<dyn FnMut() -> Option<u8>>) -> Self {
        Lexer {
            cur_char: Some(b' '),
            next_char,
            cur_token: Token { kind: TokenKind::Na, value: Value::default() },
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
            error(&format!("\"{}\" expected", get_token_name(tk)));
        }
    }

    // Get a token (like an English word, but a token consists of a kind and a
    // value.)
    pub fn get_token(&mut self) -> Token {
        let mut token = Token { kind: TokenKind::Na, value: Value::default() };

        // skip white space
        while is_white_space(self.cur_char) {
            self.cur_char = (self.next_char)();
        }

        match self.cur_char {
            None => {
                // end of file
                token.kind = TokenKind::Eof;
            }
            Some(c) if c.is_ascii_digit() => {
                // number
                // FIXME:
                // checking integer overflow;
                let mut num_val: i64 = 0;
                token.kind = TokenKind::Num;
                while let Some(d) = self.cur_char.filter(|c| c.is_ascii_digit()) {
                    num_val = num_val * 10 + (d - b'0') as i64;
                    self.cur_char = (self.next_char)();
                }
                token.value.num_val = num_val;
                token.value.name = num_val.to_string();
                token.value.name.truncate(MAX_ID_LEN - 1);
            }
            Some(c) => {
                // '+','-','*','/'
                token.kind = get_token_kind_of_char(c);
                if token.kind != TokenKind::Na {
                    token.value.name.push(c as char);
                    self.cur_char = (self.next_char)();
                } else {
                    error(&format!("Out of our alphabet: char '{}' or '0x{:x}'", c as char, c));
                }
            }
        }
        token
    }
}
