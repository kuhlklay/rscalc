use crate::parser::Token;

pub struct Lexer<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self { Self { input, pos: 0 } }

    fn peek(&self) -> Option<char> { self.input[self.pos..].chars().next() }

    fn bump(&mut self) -> Option<char> {
        if self.pos >= self.input.len() { return None; }
        let mut it = self.input[self.pos..].char_indices();
        let (_, ch) = it.next().unwrap();
        if let Some((next_byte, _)) = it.next() { self.pos += next_byte; } 
        else { self.pos = self.input.len(); }
        Some(ch)
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() { if c.is_whitespace() { self.bump(); } else { break; } }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();
        let ch = match self.bump() { Some(c) => c, None => return Token::EOF };
        match ch {
            '+' => Token::Plus,
            '-' => {
                if let Some('>') = self.peek() {
                    self.bump(); // consume '>'
                    self.skip_whitespace();
                    // falls direkt ein '[' kommt
                    if let Some('[') = self.peek() {
                        self.bump(); // consume '['
                        let mut unit = String::new();
                        while let Some(c) = self.peek() {
                            if c == ']' { self.bump(); break; }
                            unit.push(self.bump().unwrap());
                        }
                        Token::ArrowUnit(unit)
                    } else {
                        Token::ArrowUnit("".into()) // falls kein '['
                    }
                } else {
                    Token::Minus
                }
            }
            '*' => Token::Star,
            '/' => Token::Slash,
            '^' => Token::Caret,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            '=' => {
                if let Some('=') = self.peek() { self.bump(); Token::EqEq } else { Token::Equal }
            },
            '<' => {
                if let Some('=') = self.peek() { self.bump(); Token::LessEq } else { Token::Less }
            },
            '>' => {
                if let Some('=') = self.peek() { self.bump(); Token::GreaterEq } else { Token::Greater }
            },
            '!' => {
                if let Some('=') = self.peek() { self.bump(); Token::NotEq } else { Token::Not }
            },
            '&' => { if let Some('&') = self.peek() { self.bump(); Token::And } else { Token::EOF } },
            '|' => { if let Some('|') = self.peek() { self.bump(); Token::Or } else { Token::EOF } },
            '[' => {
                let mut unit = String::new();
                while let Some(c) = self.peek() {
                    if c == ']' { self.bump(); break; }
                    unit.push(self.bump().unwrap());
                }
                Token::UnitSuffix(unit) // NEU
            }
            c if c.is_ascii_digit() || c == '.' => self.read_number(c),
            c if c.is_alphabetic() || c == '_' => self.read_ident(c),
            _ => Token::EOF,
        }
    }

    fn read_number(&mut self, first: char) -> Token {
        let mut s = String::new();
        s.push(first);
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '.' { s.push(self.bump().unwrap()); } else { break; }
        }
        let num = s.parse::<f64>().unwrap_or(f64::NAN);

        // Check for [unit]
        if let Some('[') = self.peek() {
            self.bump();
            let mut unit = String::new();
            while let Some(c) = self.peek() {
                if c == ']' { self.bump(); break; }
                unit.push(self.bump().unwrap());
            }
            return Token::NumberWithUnit(num, unit);
        }
        Token::Number(num)
    }

    fn read_ident(&mut self, first: char) -> Token {
        let mut s = String::new();
        s.push(first);
        while let Some(c) = self.peek() { if c.is_alphanumeric() || c == '_' { s.push(self.bump().unwrap()); } else { break; } }
        Token::Ident(s)
    }

    pub fn tokenize(mut self) -> Vec<Token> {
        let mut v = Vec::new();
        loop {
            let t = self.next_token();
            v.push(t.clone());
            if let Token::EOF = t { break; }
        }
        v
    }
}
