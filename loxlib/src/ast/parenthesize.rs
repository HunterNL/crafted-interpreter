use core::fmt;
use std::fmt::{Formatter, Write};

use crate::ast::{Binary, Expression, Grouping, Literal, Unary, Visitor};

struct ParenWrapper<'a> {
    inner: &'a Expression,
}

struct ParenthesizeVisitor<'fmt, 'buf> {
    formatter: &'fmt mut Formatter<'buf>,
}

impl Visitor for ParenthesizeVisitor<'_, '_> {
    type Output = Result<(), std::fmt::Error>;
    fn visit_expression(&mut self, e: &Expression) -> Result<(), std::fmt::Error> {
        match e {
            Expression::Literal(literal) => self.visit_literal(literal),
            Expression::Unary(unary) => self.visit_unary(unary),
            Expression::Binary(binary) => self.visit_binary(binary),
            Expression::Grouping(grouping) => self.visit_grouping(grouping),
        }
    }

    fn visit_literal(&mut self, literal: &Literal) -> Result<(), std::fmt::Error> {
        write!(self.formatter, "{literal}")
    }

    fn visit_unary(&mut self, unary: &Unary) -> Result<(), std::fmt::Error> {
        write!(self.formatter, "({} ", unary.operator)?;

        self.visit_expression(&unary.expression)?;
        write!(self.formatter, ")")
    }

    fn visit_binary(&mut self, binary: &Binary) -> Result<(), std::fmt::Error> {
        write!(self.formatter, "({} ", binary.operator)?;
        self.visit_expression(&binary.a)?;
        self.formatter.write_char(' ')?;
        self.visit_expression(&binary.b)?;
        self.formatter.write_char(')')
    }

    fn visit_grouping(&mut self, grouping: &Grouping) -> Result<(), std::fmt::Error> {
        self.formatter.write_str("(group ")?;
        self.visit_expression(&grouping.inner)?;
        self.formatter.write_str(")")
    }

    fn visit_program(&mut self, program: &super::Program) -> Self::Output {
        self.formatter.write_str("(program ")?;
        for statement in &program.statements {
            self.visit_statement(statement)?;
        }
        self.formatter.write_str(")")
    }

    fn visit_statement(&mut self, statement: &super::Statement) -> Self::Output {
        match statement {
            super::Statement::Expression(expression) => self.visit_expression(expression),
            super::Statement::PrintStatement(expression) => {
                self.formatter.write_str("(print )")?;
                self.visit_expression(expression)?;
                self.formatter.write_str(")")
            }
        }
    }
}

impl fmt::Display for ParenWrapper<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        let mut visitor = ParenthesizeVisitor { formatter: f };
        visitor.visit_expression(self.inner)
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{Binary, BinaryOperator, Expression, Grouping, Literal, Unary, UnaryOperator};

    use super::*;

    #[test]
    fn test_parenthesis() {
        let tree = Binary {
            a: Expression::unary(Unary {
                operator: UnaryOperator::Minus,
                expression: Expression::literal(Literal::Number(123.0)),
            }),
            b: Expression::grouping(Grouping {
                inner: (Expression::Literal(Literal::Number(45.67))),
            }),
            operator: BinaryOperator::Star,
        };

        let display_tree = Expression::binary(tree);

        let wrapper = ParenWrapper {
            inner: &display_tree,
        };
        let output = wrapper.to_string();

        assert_eq!(output, "(* (- 123) (group 45.67))")
    }
}
