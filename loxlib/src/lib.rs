use crate::{
    ast::{Expression, Program},
    parser::{Parser, ParserError},
    scanner::Token,
};

mod ast;
mod parser;
mod scanner;
use scanner::Scanner;

pub use ast::evaluate_expression;
pub use ast::expression_to_string;
pub use ast::program_to_string;
pub use ast::run_program;

pub fn scan_tokens(str: &str) -> Vec<Token> {
    Scanner::new(str).scan_tokens()
}

pub fn parse_program(tokens: &[Token]) -> (Option<Program>, Vec<ParserError>) {
    Parser::new(tokens).parse()
}

pub fn parse_expression(tokens: &[Token]) -> (Option<Expression>, Vec<ParserError>) {
    Parser::new(tokens).parse_expression()
}

#[cfg(test)]
mod tests {
    use crate::ast::{Binary, Literal};

    use super::*;

    fn scanparse(s: &str) -> Option<Expression> {
        parse_expression(&scan_tokens(s)).0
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
