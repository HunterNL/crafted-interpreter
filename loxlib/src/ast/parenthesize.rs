use core::fmt;
use std::fmt::{Formatter, Write};

use crate::ast::{Binary, Expression, Grouping, Literal, Unary};
pub fn parenthesize_expression(f: &mut Formatter, e: &Expression) -> Result<(), fmt::Error> {
    match e {
        Expression::Literal(literal) => parenthesize_literal(f, literal),
        Expression::Unary(unary) => parenthesize_unary(f, unary),
        Expression::Binary(binary) => parenthesize_binary(f, binary),
        Expression::Grouping(grouping) => parenthesize_grouping(f, grouping),
    }
}

pub fn parenthesize_literal(f: &mut Formatter, e: &Literal) -> Result<(), fmt::Error> {
    match e {
        Literal::Number(n) => write!(f, "{n}"),
        Literal::String(s) => write!(f, "({s})"),
        Literal::True => f.write_str("true"),
        Literal::False => f.write_str("false"),
        Literal::Nil => f.write_str("nil"),
    }
}
pub fn parenthesize_unary(f: &mut Formatter, e: &Unary) -> Result<(), fmt::Error> {
    write!(f, "({} ", e.operator)?;

    parenthesize_expression(f, &e.expression)?;
    write!(f, ")")
}
pub fn parenthesize_binary(f: &mut Formatter, e: &Binary) -> Result<(), fmt::Error> {
    write!(f, "({} ", e.operator)?;
    parenthesize_expression(f, &e.a)?;
    f.write_char(' ')?;
    parenthesize_expression(f, &e.b)?;
    f.write_char(')')
}
pub fn parenthesize_grouping(f: &mut Formatter, e: &Grouping) -> Result<(), fmt::Error> {
    f.write_str("(group ")?;
    parenthesize_expression(f, &e.inner)?;
    f.write_str(")")
}

struct ParenWrapper<'a> {
    inner: &'a Expression,
}

impl<'a> fmt::Display for ParenWrapper<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        parenthesize_expression(f, self.inner)
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{Binary, Expression, Grouping, Literal, Operator, Unary, UnaryOperator};

    use super::*;

    #[test]
    fn test_parenthesis() {
        // let tree = Binary {
        //     a: Expression::Unary(Unary {
        //         operator: UnaryOperator::Minus,
        //         expression: Expression::Literal(Literal::Number(123.0)),
        //     }),
        //     b: Expression::Grouping(Grouping::Expression(Expression::Literal(Literal::Number(
        //         45.67,
        //     )))),
        //     operator: Operator::Star,
        // };

        let tree = Binary {
            a: Expression::unary(Unary {
                operator: UnaryOperator::Minus,
                expression: Expression::literal(Literal::Number(123.0)),
            }),
            b: Expression::grouping(Grouping {
                inner: (Expression::Literal(Literal::Number(45.67))),
            }),
            operator: Operator::Star,
        };

        let display_tree = Expression::binary(tree);

        let wrapper = ParenWrapper {
            inner: &display_tree,
        };
        let output = wrapper.to_string();

        assert_eq!(output, "(* (- 123) (group 45.67))")

        // assert_eq!(f.fill())
    }
}
