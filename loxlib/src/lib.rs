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
    fn peek(&self) -> Option<char> {
        self.source.chars().next()
    }

    pub fn scan_tokens(&mut self) -> Vec<TokenKind> {
        let mut out = vec![];
        // let mut source = self.source;
        while !self.source.is_empty() {
            println!("{}", self.source);
            let token = self.scan_token();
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
            _ => None,
        }
    }
}

enum ScannerError {}
