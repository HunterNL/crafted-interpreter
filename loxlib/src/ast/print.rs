use core::fmt;
use std::fmt::{Formatter, Write};

use crate::ast::{Binary, Expression, Grouping, Literal, Program, Unary, Visitor};

struct PrintWrapper<'a> {
    inner: &'a Program,
}

struct PrintWrapperExpression<'a> {
    inner: &'a Expression,
}

struct PrintVisitor<'fmt, 'buf> {
    formatter: &'fmt mut Formatter<'buf>,
}

impl Visitor for PrintVisitor<'_, '_> {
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
        write!(self.formatter, "{}", unary.operator)?;
        self.visit_expression(&unary.expression)
    }

    fn visit_binary(&mut self, binary: &Binary) -> Result<(), std::fmt::Error> {
        self.visit_expression(&binary.a)?;
        write!(self.formatter, "{}", binary.operator)?;
        self.visit_expression(&binary.b)
    }

    fn visit_grouping(&mut self, grouping: &Grouping) -> Result<(), std::fmt::Error> {
        self.formatter.write_str("(")?;
        self.visit_expression(&grouping.inner)?;
        self.formatter.write_str(")")
    }

    fn visit_program(&mut self, program: &super::Program) -> Self::Output {
        for statement in &program.statements {
            self.visit_statement(statement)?
        }

        Ok(())
    }

    fn visit_statement(&mut self, statement: &super::Statement) -> Self::Output {
        match statement {
            super::Statement::Expression(expression) => {
                self.visit_expression(expression)?;
                self.formatter.write_char(';')
            }
            super::Statement::PrintStatement(expression) => {
                self.formatter.write_str("print ")?;
                self.visit_expression(expression)?;
                self.formatter.write_char(';')
            }
        }
    }
}

impl fmt::Display for PrintWrapper<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        let mut visitor = PrintVisitor { formatter: f };
        visitor.visit_program(self.inner)
    }
}

impl fmt::Display for PrintWrapperExpression<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        let mut visitor = PrintVisitor { formatter: f };
        visitor.visit_expression(self.inner)
    }
}

pub fn expression_to_string(e: &Expression) -> String {
    PrintWrapperExpression { inner: e }.to_string()
}

pub fn program_to_string(e: &Program) -> String {
    PrintWrapper { inner: e }.to_string()
}
