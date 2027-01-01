use std::{collections::HashMap, sync::LazyLock};

use crate::{
    error,
    token::{Token, TokenType, Value},
};

static KEYWORDS: LazyLock<HashMap<&'static str, TokenType>> = LazyLock::new(|| {
    HashMap::from([
        ("and", TokenType::And),
        ("class", TokenType::Class),
        ("else", TokenType::Else),
        ("false", TokenType::False),
        ("for", TokenType::For),
        ("fun", TokenType::Fun),
        ("if", TokenType::If),
        ("nil", TokenType::Nil),
        ("or", TokenType::Or),
        ("print", TokenType::Print),
        ("return", TokenType::Return),
        ("super", TokenType::Super),
        ("this", TokenType::This),
        ("true", TokenType::True),
        ("var", TokenType::Var),
        ("while", TokenType::While),
    ])
});

pub struct Scanner {
    source: String,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: usize,
}

impl Scanner {
    pub fn new(source: String) -> Self {
        Scanner {
            source,
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
        }
    }

    pub fn scan_tokens(&mut self) -> Vec<Token> {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }

        self.tokens
            .push(Token::new(TokenType::EOF, "".into(), Value::Nil, self.line));

        self.tokens.clone()
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn scan_token(&mut self) {
        match self.advance() {
            '(' => self.add_token(TokenType::LeftParen, Value::Nil),
            ')' => self.add_token(TokenType::RightParen, Value::Nil),
            '{' => self.add_token(TokenType::LeftBrace, Value::Nil),
            '}' => self.add_token(TokenType::RightBrace, Value::Nil),
            ',' => self.add_token(TokenType::Comma, Value::Nil),
            '.' => self.add_token(TokenType::Dot, Value::Nil),
            '-' => self.add_token(TokenType::Minus, Value::Nil),
            '+' => self.add_token(TokenType::Plus, Value::Nil),
            ';' => self.add_token(TokenType::Semicolon, Value::Nil),
            '*' => self.add_token(TokenType::Star, Value::Nil),
            '!' => {
                let ty = if self.matches('=') {
                    TokenType::BangEqual
                } else {
                    TokenType::Bang
                };
                self.add_token(ty, Value::Nil);
            }
            '=' => {
                let ty = if self.matches('=') {
                    TokenType::EqualEqual
                } else {
                    TokenType::Equal
                };
                self.add_token(ty, Value::Nil);
            }
            '<' => {
                let ty = if self.matches('=') {
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                };
                self.add_token(ty, Value::Nil);
            }
            '>' => {
                let ty = if self.matches('=') {
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                };
                self.add_token(ty, Value::Nil);
            }
            '/' => {
                if self.matches('/') {
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                } else {
                    self.add_token(TokenType::Slash, Value::Nil);
                }
            }
            c if c.is_whitespace() => {} // ignore whitespace
            '\n' => self.line += 1,
            '"' => self.string(),
            c if c.is_digit(10) => self.number(),
            c if c.is_ascii_alphabetic() || c == '_' => self.identifier(),
            c => error(self.line, format!("unexpected character: {c}")),
        }
    }

    fn identifier(&mut self) {
        while self.peek().is_ascii_alphanumeric() || self.peek() == '_' {
            self.advance();
        }

        let text = &self.source[self.start..self.current];
        let ty = KEYWORDS.get(text).copied().unwrap_or(TokenType::Identifier);

        self.add_token(ty, Value::Nil);
    }

    fn number(&mut self) {
        while self.peek().is_digit(10) {
            self.advance();
        }

        // Look for a fractional part.
        if self.peek() == '.' && self.peek_next().is_digit(10) {
            // consume the '.'
            self.advance();

            while self.peek().is_digit(10) {
                self.advance();
            }
        }

        self.add_token(
            TokenType::Number,
            Value::Number(
                self.source[self.start..self.current]
                    .parse()
                    .expect("unable to parse number"),
            ),
        )
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            '\0'
        } else {
            self.source
                .chars()
                .nth(self.current + 1)
                .expect("failed to get char at {self.current + 1}")
        }
    }

    fn string(&mut self) {
        while self.peek() != '"' && !self.is_at_end() {
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
        }

        if self.is_at_end() {
            error(self.line, "unterminated string".into());
        }

        self.advance(); // the closing '"'

        // Trim the surrounding '"'
        let start = self.start + 1;
        let end = self.current - 1;
        let s = self.source[start..end].to_string();
        self.add_token(TokenType::String, Value::String(s));
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source
                .chars()
                .nth(self.current)
                .expect("failed to get char at {self.current}")
        }
    }

    fn add_token(&mut self, ty: TokenType, literal: Value) {
        let text = &self.source[self.start..self.current];
        self.tokens
            .push(Token::new(ty, text.to_string(), literal, self.line));
    }

    fn advance(&mut self) -> char {
        let c = self
            .source
            .chars()
            .nth(self.current)
            .expect("failed to get char at {self.current}");
        self.current += 1;
        c
    }

    fn matches(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }

        if self
            .source
            .chars()
            .nth(self.current)
            .expect("failed to get char at {self.current}")
            != expected
        {
            return false;
        }

        self.current += 1;

        true
    }
}
