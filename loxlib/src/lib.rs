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
    Number(f64),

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

    fn matches_predicate<P>(&mut self, func: P) -> bool
    where
        P: FnOnce(char) -> bool,
    {
        let out = self.source.chars().next();
        if out.is_some_and(func) {
            self.source = self.source.get(1..self.source.len()).unwrap();
            true
        } else {
            false
        }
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
            num if num.is_ascii_digit() => self.number_literal(num),
            ident_start if ident_start.is_ascii_alphabetic() || ident_start == '_' => {
                self.identifier(ident_start)
            }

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

    fn number_literal(&mut self, initial_char: char) -> Option<TokenKind> {
        let mut out = String::new();
        out.push(initial_char);
        loop {
            let peek = self.peek();
            if peek.is_some_and(is_number_component) {
                out.push(self.advance().unwrap());
            } else {
                let f: f64 = out.parse().unwrap();
                return Some(TokenKind::Number(f));
            }
        }
    }

    fn identifier(&mut self, ident_start: char) -> Option<TokenKind> {
        let mut identifier = String::new();
        identifier.push(ident_start);
        loop {
            let peek = self.peek();
            if peek.is_some_and(is_identifier_component) {
                let c = self.advance().unwrap();
                identifier.push(c);
            } else {
                return Some(identifier_or_keyword(&identifier));
            }
        }
    }
}

fn identifier_or_keyword(identifier: &str) -> TokenKind {
    match identifier {
        "and" => TokenKind::And,
        "class" => TokenKind::Class,
        "else" => TokenKind::Else,
        "false" => TokenKind::False,
        "for" => TokenKind::For,
        "fun" => TokenKind::Fun,
        "if" => TokenKind::If,
        "nil" => TokenKind::Nil,
        "or" => TokenKind::Or,
        "print" => TokenKind::Print,
        "return" => TokenKind::Return,
        "super" => TokenKind::Super,
        "this" => TokenKind::This,
        "true" => TokenKind::True,
        "var" => TokenKind::Var,
        "while" => TokenKind::While,
        ident => TokenKind::Identifier(ident.to_string()),
    }
}

fn is_number_component(c: char) -> bool {
    match c {
        num if num.is_ascii_digit() => true,
        // '-' => true,
        '.' => true,
        _ => false,
    }
}

fn is_identifier_component(c: char) -> bool {
    match c {
        num if num.is_ascii_alphanumeric() => true,
        '_' => true,
        _ => false,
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

    #[test]
    fn number_literals() {
        for (input, expected) in &[
            ("1", vec![TK::Number(1.0), TK::Eof]),
            (
                "1 2 3",
                vec![TK::Number(1.0), TK::Number(2.0), TK::Number(3.0), TK::Eof],
            ),
            (
                "1+2+3",
                vec![
                    TK::Number(1.0),
                    TK::Plus,
                    TK::Number(2.0),
                    TK::Plus,
                    TK::Number(3.0),
                    TK::Eof,
                ],
            ),
            ("1.5", vec![TK::Number(1.5), TK::Eof]),
            // ("-1.5", vec![TK::Number(-1.5), TK::Eof]),
            ("1.508", vec![TK::Number(1.508), TK::Eof]),
        ] {
            let output = Scanner::new(input).scan_tokens();
            assert_eq!(&output, expected);

            // assert!(false)
        }
    }

    #[test]
    fn identifiers_and_keywords() {
        for (input, expected) in &[
            ("or", vec![TK::Or, TK::Eof]),
            (
                "orchid",
                vec![TK::Identifier("orchid".to_string()), TK::Eof],
            ),
            (
                "{foo}",
                vec![
                    TK::LeftBrace,
                    TK::Identifier("foo".to_string()),
                    TK::RightBrace,
                    TK::Eof,
                ],
            ),
            // ("orchid", vec![TK::Or, TK::Eof]),
        ] {
            let output = Scanner::new(input).scan_tokens();
            assert_eq!(&output, expected);

            // assert!(false)
        }
    }
}
