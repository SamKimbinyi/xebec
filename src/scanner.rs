use crate::token::{Token, TokenType};

pub struct Scanner {
    source: String,
    start: usize,
    current: usize,
    line: usize,
}

impl Scanner {
    pub fn new(source: &str) -> Self {
        println!("We scanning!");
        Self {
            source: "New Source".to_string(),
            start: 0,
            current: 0,
            line: 0,
        }
    }

    pub fn is_at_end(&self) -> bool {
        self.current > self.source.len()
    }

    pub fn scan_token(&self) -> Token {
        todo!()
    }

    pub fn scan_tokens(&mut self) -> Vec<Token> {
        let mut tokens: Vec<Token> = Vec::new();
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }

        tokens.push(Token::new(TokenType::EOF, "".to_string(), None, self.line));
        tokens
    }
}
