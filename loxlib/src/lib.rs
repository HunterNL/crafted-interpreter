use crate::scanner::TokenKind;

mod ast;
mod scanner;
use scanner::Scanner;

pub fn scan_tokens(str: &str) -> Vec<TokenKind> {
    Scanner::new(str).scan_tokens()
}
