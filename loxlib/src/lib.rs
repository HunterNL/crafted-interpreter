pub fn hello() {
    println!("hello");
}

pub struct Scanner<'a> {
    source: &'a str,
    out: Vec<TokenKind>,
    errors: Vec<String>,
}

pub struct TokenIterator<'a> {
    source: &'a str,
    errors: Vec<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two character tokens.
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals.
    Identifier(String),
    String(String),
    Number(String),

    // Keywords.
    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    Eof,
}

// impl Iterator for TokenIterator<'_> {
//     type Item = TokenKind;

//     fn next(&mut self) -> Option<Self::Item> {
//         todo!()
//     }
// }

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            out: vec![],
            errors: vec![],
        }
    }

    // pub fn tokens(&self) -> TokenIterator<'_> {
    //     return TokenIterator {
    //         source: self.source,
    //         errors: vec![],
    //     };
    // }
    fn advance(&mut self) -> Option<char> {
        let out = self.source.chars().next();
        self.source = self.source.get(1..self.source.len()).unwrap();
        out
    }
    fn consume(&mut self, c: char) -> Option<char> {
        let out = self.source.chars().next();
        if out != Some(c) {
            return None;
        }
        self.source = self.source.get(1..self.source.len()).unwrap();
        out
    }

    fn matches(&mut self, c: char) -> bool {
        let out = self.source.chars().next();
        if out != Some(c) {
            return false;
        }
        self.source = self.source.get(1..self.source.len()).unwrap();
        true
    }

    fn peek(&self) -> Option<char> {
        self.source.chars().next()
    }

    pub fn scan_tokens(mut self) -> Vec<TokenKind> {
        let mut out = vec![];
        // let mut source = self.source;
        while !self.source.is_empty() {
            println!("{}", self.source);
            let token = self.scan_token();

            println!("{}", self.source);
            if let Some(t) = token {
                out.push(t)
            }
        }

        out.push(TokenKind::Eof);

        out
    }

    fn scan_token(&mut self) -> Option<TokenKind> {
        match self.advance()? {
            '(' => Some(TokenKind::LeftParen),
            ')' => Some(TokenKind::RightParen),
            '{' => Some(TokenKind::LeftBrace),
            '}' => Some(TokenKind::RightBrace),
            ',' => Some(TokenKind::Comma),
            '.' => Some(TokenKind::Dot),
            '-' => Some(TokenKind::Minus),
            '+' => Some(TokenKind::Plus),
            ';' => Some(TokenKind::Semicolon),
            '*' => Some(TokenKind::Star),
            '!' => {
                if self.matches('=') {
                    Some(TokenKind::BangEqual)
                } else {
                    Some(TokenKind::Bang)
                }
            }
            '=' => {
                if self.matches('=') {
                    Some(TokenKind::EqualEqual)
                } else {
                    Some(TokenKind::Equal)
                }
            }
            '<' => {
                if self.matches('=') {
                    Some(TokenKind::LessEqual)
                } else {
                    Some(TokenKind::Less)
                }
            }
            '>' => {
                if self.matches('=') {
                    Some(TokenKind::GreaterEqual)
                } else {
                    Some(TokenKind::Greater)
                }
            }
            '/' => {
                if self.matches('/') {
                    self.advance_to_next_line();
                    None
                } else {
                    Some(TokenKind::Slash)
                }
            }
            '"' => self.string_literal(),
            _ => None,
        }
    }

    fn advance_to_next_line(&mut self) {
        self.seek('\n');
    }

    fn seek(&mut self, arg: char) -> Option<String> {
        match self.source.split_once(arg) {
            Some((skipped, remainder)) => {
                self.source = remainder;
                return Some(skipped.to_string());
            }
            None => self.source = "",
        };
        None
    }

    fn string_literal(&mut self) -> Option<TokenKind> {
        let content = self.seek('"')?;
        Some(TokenKind::String(content))
    }
}

enum ScannerError {}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind as TK;

    #[test]
    fn parse_a() {
        for (input, expected) in &[
            ("!", vec![TK::Bang, TK::Eof]),
            ("!=", vec![TK::BangEqual, TK::Eof]),
            ("==", vec![TK::EqualEqual, TK::Eof]),
            ("/", vec![TK::Slash, TK::Eof]),
        ] {
            let output = Scanner::new(input).scan_tokens();
            assert_eq!(&output, expected);

            // assert!(false)
        }
    }
    #[test]
    fn comments() {
        for (input, expected) in &[
            ("// aaaaaaa", vec![TK::Eof]),
            ("// // //\n", vec![TK::Eof]),
            ("// // //", vec![TK::Eof]),
            ("**// // ** //", vec![TK::Star, TK::Star, TK::Eof]),
            (
                "**// // ** //\n + // -",
                vec![TK::Star, TK::Star, TK::Plus, TK::Eof],
            ),
        ] {
            let output = Scanner::new(input).scan_tokens();
            assert_eq!(&output, expected);

            // assert!(false)
        }
    }

    #[test]
    fn string_literals() {
        for (input, expected) in &[
            (
                "*\"foo\"",
                vec![TK::Star, TK::String("foo".to_string()), TK::Eof],
            ),
            (
                "*\"foo\"",
                vec![TK::Star, TK::String("foo".to_string()), TK::Eof],
            ),
            (
                "*\"foo\"",
                vec![TK::Star, TK::String("foo".to_string()), TK::Eof],
            ),
        ] {
            let output = Scanner::new(input).scan_tokens();
            assert_eq!(&output, expected);

            // assert!(false)
        }
    }
}
