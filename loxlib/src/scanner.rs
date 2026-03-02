mod parser;
pub struct Scanner<'a> {
    source: &'a str,
}

pub struct TokenIterator<'a> {
    source: &'a str,
    errors: Vec<String>,
}

struct Position {
    offset: u32,
    column: u32,
}

pub enum Kind {}

pub struct Token {
    // position: Position,
    offset: usize,
    length: usize,
    kind: Kind,
}

impl Iterator for TokenIterator<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source }
    }

    pub fn tokens(&self) -> TokenIterator<'_> {
        return TokenIterator {
            source: self.source,
            errors: vec![],
        };
    }
}

enum ScannerError {}
