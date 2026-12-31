use crate::{
    span::Span,
    symbol::{Interner, Symbol},
};

pub struct Lexer {
    src: Vec<u8>,
    pub interner: Interner,
    pos: usize,
}

impl Lexer {
    pub fn new(src: String) -> Self {
        Lexer {
            src: src.into_bytes(),
            interner: Interner::default(),
            pos: 0,
        }
    }
    pub fn next(&mut self) -> Token {
        let newline_before = self.skip_whitespace();
        let start = self.pos;

        let kind = match self.bump() {
            Some(b'(') => TokenKind::LParen,
            Some(b')') => TokenKind::RParen,
            Some(b'{') => TokenKind::LBrace,
            Some(b'}') => TokenKind::RBrace,

            Some(b',') => TokenKind::Comma,
            Some(b':') => {
                if self.peek() == Some(b'=') {
                    self.bump();
                    TokenKind::ColonEquals
                } else {
                    TokenKind::Colon
                }
            }

            Some(b'<') => {
                if self.peek() == Some(b'=') {
                    self.bump();
                    TokenKind::LessEqual
                } else {
                    TokenKind::Less
                }
            }
            Some(b'>') => {
                if self.peek() == Some(b'=') {
                    self.bump();
                    TokenKind::GreaterEqual
                } else {
                    TokenKind::Greater
                }
            }

            Some(b'=') => TokenKind::Equals,
            Some(b'+') => TokenKind::Plus,
            Some(b'-') => TokenKind::Minus,
            Some(b'*') => TokenKind::Star,
            Some(b'/') => TokenKind::Slash,

            Some(c) if c.is_ascii_digit() => {
                while self.peek().map_or(false, |c| c.is_ascii_digit()) {
                    self.pos += 1;
                }
                let i = std::str::from_utf8(&self.src[start..self.pos])
                    .unwrap()
                    .parse::<i64>()
                    .unwrap();
                TokenKind::Int(i)
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => {
                while self
                    .peek()
                    .map_or(false, |c| c.is_ascii_alphanumeric() || c == b'_')
                {
                    self.pos += 1;
                }

                let text = std::str::from_utf8(&self.src[start..self.pos]).unwrap();
                match text {
                    "fn" => TokenKind::Fn,
                    "if" => TokenKind::If,
                    "else" => TokenKind::Else,
                    "mut" => TokenKind::Mut,
                    _ => TokenKind::Ident(self.interner.intern(text)),
                }
            }

            None => TokenKind::Eof,
            _ => TokenKind::Error,
        };

        Token {
            kind,
            span: Span {
                start,
                end: self.pos,
            },
            newline_before,
        }
    }

    fn bump(&mut self) -> Option<u8> {
        let c = self.src.get(self.pos).copied();
        self.pos += 1;
        c
    }
    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }
    fn skip_whitespace(&mut self) -> bool {
        let mut newline = false;

        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\r') => self.pos += 1,
                Some(b'\n') => {
                    newline = true;
                    self.pos += 1;
                }
                Some(b'#') => {
                    while let Some(c) = self.peek() {
                        if c == b'\n' {
                            break;
                        }
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }

        newline
    }
}

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub newline_before: bool,
}
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum TokenKind {
    Fn,
    If,
    Else,
    Mut,

    Int(i64),
    Ident(Symbol),

    LParen,
    RParen,
    LBrace,
    RBrace,

    ColonEquals,
    Colon,
    Comma,

    Plus,
    Minus,
    Star,
    Slash,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    Equals,

    Error,
    Eof,
}
