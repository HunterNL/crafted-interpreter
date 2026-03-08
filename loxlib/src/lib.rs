use crate::{
    ast::Expression,
    parser::Parser,
    scanner::{Token, TokenKind},
};

mod ast;
mod parser;
mod scanner;
use scanner::Scanner;

pub use ast::expression_to_string;

pub fn scan_tokens(str: &str) -> Vec<Token> {
    Scanner::new(str).scan_tokens()
}

pub fn parse_tokens(tokens: &[Token]) -> Option<Expression> {
    Parser::new(tokens).parse()
}

#[cfg(test)]
mod tests {
    use crate::ast::{Binary, Literal};

    use super::*;

    fn scanparse(s: &str) -> Option<Expression> {
        parse_tokens(&scan_tokens(s))
    }

    #[test]
    fn literals() {
        for (input, expected) in [
            ("1", Expression::literal(Literal::Number(1.0))),
            ("false", Expression::literal(Literal::False)),
            ("nil", Expression::literal(Literal::Nil)),
        ] {
            let output = scanparse(input).unwrap();
            assert_eq!(output, expected);
        }
    }

    #[test]
    fn binary() {
        let literal_one = Literal::Number(1.0);
        for (input, expected) in [
            (
                "1+1",
                Expression::binary(Binary::new(
                    Expression::literal(literal_one.clone()),
                    Expression::literal(literal_one.clone()),
                    ast::BinaryOperator::Plus,
                )),
            ),
            (
                "1*1",
                Expression::binary(Binary::new(
                    Expression::literal(literal_one.clone()),
                    Expression::literal(literal_one.clone()),
                    ast::BinaryOperator::Star,
                )),
            ),
        ] {
            let output = scanparse(input).unwrap();
            assert_eq!(output, expected);
        }
    }
}
