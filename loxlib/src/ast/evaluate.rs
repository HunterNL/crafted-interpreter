use core::fmt;
use std::{
    fmt::{Display, Formatter, Write},
    mem::discriminant,
};

use crate::ast::{
    Binary, BinaryOperator, Expression, Grouping, Literal, Program, Unary, UnaryOperator, Visitor,
};

struct EvaluationVisitor {
    // formatter: &'fmt mut Formatter<'buf>,
}

pub fn evaluate_expression(e: &Expression) -> Result<LoxValue, EvaluationError> {
    let mut v = EvaluationVisitor {};
    v.visit_expression(e)
}

pub fn run_program(p: &Program) -> Result<(), EvaluationError> {
    let mut v = EvaluationVisitor {};
    v.visit_program(p).map(|_| ())
}
pub enum LoxValue {
    String(String),
    Number(f64),
    Nil,
    Bool(bool),
}

impl LoxValue {
    pub fn kind(&self) -> LoxValueKind {
        match self {
            LoxValue::String(_) => LoxValueKind::String,
            LoxValue::Number(_) => LoxValueKind::Number,
            LoxValue::Nil => LoxValueKind::Nil,
            LoxValue::Bool(_) => LoxValueKind::Bool,
        }
    }
}

impl Display for LoxValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            LoxValue::String(s) => write!(f, "\"{s}\""),
            LoxValue::Number(n) => write!(f, "{n}"),
            LoxValue::Nil => f.write_str("Nil"),
            LoxValue::Bool(true) => f.write_str("true"),
            LoxValue::Bool(false) => f.write_str("false"),
        }
    }
}

impl From<Literal> for LoxValue {
    fn from(value: Literal) -> Self {
        match value {
            Literal::Number(n) => LoxValue::Number(n),
            Literal::String(s) => LoxValue::String(s),
            Literal::True => LoxValue::Bool(true),
            Literal::False => LoxValue::Bool(false),
            Literal::Nil => LoxValue::Nil,
        }
    }
}

enum LoxValueKind {
    String,
    Number,
    Nil,
    Bool,
}

impl Display for LoxValueKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            LoxValueKind::String => f.write_str("String"),
            LoxValueKind::Number => f.write_str("Number"),
            LoxValueKind::Nil => f.write_str("Nil"),
            LoxValueKind::Bool => f.write_str("Bool"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum EvaluationError {
    #[error("{0}")]
    Plain(String),
}

impl Visitor for EvaluationVisitor {
    type Output = Result<LoxValue, EvaluationError>;
    fn visit_expression(&mut self, e: &Expression) -> Result<LoxValue, EvaluationError> {
        match e {
            Expression::Literal(literal) => self.visit_literal(literal),
            Expression::Unary(unary) => self.visit_unary(unary),
            Expression::Binary(binary) => self.visit_binary(binary),
            Expression::Grouping(grouping) => self.visit_grouping(grouping),
        }
    }

    fn visit_literal(&mut self, literal: &Literal) -> Result<LoxValue, EvaluationError> {
        Ok(literal.clone().into())
    }

    fn visit_unary(&mut self, unary: &Unary) -> Result<LoxValue, EvaluationError> {
        type O = UnaryOperator;
        let value = self.visit_expression(&unary.expression)?;

        // SPECIFICATION DEVIATION
        // Lox is supposed to evaluate non-booleans into booleans, I'm not a fan
        match (&unary.operator, value) {
            (O::Minus, LoxValue::String(_)) => {
                Err(EvaluationError::Plain("cannot negate string".to_owned()))
            }
            (O::Minus, LoxValue::Number(n)) => Ok(LoxValue::Number(-n)),
            (O::Minus, LoxValue::Nil) => {
                Err(EvaluationError::Plain("Cannot negate nil".to_owned()))
            }
            (O::Minus, LoxValue::Bool(_)) => {
                Err(EvaluationError::Plain("Cannot negate bool".to_owned()))
            }
            (O::Bang, LoxValue::String(_)) => {
                Err(EvaluationError::Plain("Cannot invert string".to_owned()))
            }
            (O::Bang, LoxValue::Number(_)) => {
                Err(EvaluationError::Plain("Cannot invert number".to_owned()))
            }
            (O::Bang, LoxValue::Nil) => Err(EvaluationError::Plain("Cannot invert Nil".to_owned())),
            (O::Bang, LoxValue::Bool(b)) => Ok(LoxValue::Bool(!b)),
        }
    }

    fn visit_binary(&mut self, binary: &Binary) -> Result<LoxValue, EvaluationError> {
        let left = self.visit_expression(&binary.a)?;
        let right = self.visit_expression(&binary.b)?;

        type O = BinaryOperator;
        type LV = LoxValue;

        match (&binary.operator, left, right) {
            // ==
            (O::EqualEqual, LV::String(a), LV::String(b)) => Ok(LV::Bool(a == b)),
            (O::EqualEqual, LV::Nil, LV::Nil) => Ok(LV::Bool(true)),
            (O::EqualEqual, LV::Number(a), LV::Number(b)) => Ok(LV::Bool(a == b)),
            (O::EqualEqual, LV::Bool(a), LV::Bool(b)) => Ok(LV::Bool(a == b)),

            // !=
            (O::NotEqual, LV::String(a), LV::String(b)) => Ok(LV::Bool(a != b)),
            (O::NotEqual, LV::Nil, LV::Nil) => Ok(LV::Bool(false)),
            (O::NotEqual, LV::Number(a), LV::Number(b)) => Ok(LV::Bool(a != b)),
            (O::NotEqual, LV::Bool(a), LV::Bool(b)) => Ok(LV::Bool(a != b)),

            // > < <= >=
            (O::GreatherThan, LV::Number(a), LV::Number(b)) => Ok(LV::Bool(a > b)),
            (O::GreatherThanEqual, LV::Number(a), LV::Number(b)) => Ok(LV::Bool(a >= b)),
            (O::LessThan, LV::Number(a), LV::Number(b)) => Ok(LV::Bool(a < b)),
            (O::LessThanEqual, LV::Number(a), LV::Number(b)) => Ok(LV::Bool(a <= b)),

            // +
            (O::Plus, LV::Number(a), LV::Number(b)) => Ok(LV::Number(a + b)),
            (O::Plus, LV::String(mut a), LV::String(b)) => {
                a.push_str(&b);
                Ok(LV::String(a))
            }

            // *
            (O::Star, LV::Number(a), LV::Number(b)) => Ok(LV::Number(a * b)),

            // /
            (O::Slash, LV::Number(_), LV::Number(0.0)) => {
                Err(EvaluationError::Plain("Cannot divide by zero".to_owned()))
            }
            (O::Slash, LV::Number(a), LV::Number(b)) => Ok(LV::Number(a / b)),

            //-
            (O::Minus, LV::Number(a), LV::Number(b)) => Ok(LV::Number(a - b)),

            // Fallthroughs
            (_, a, b) if discriminant(&a) != discriminant(&b) => Err(EvaluationError::Plain(
                format!("Cannot mix types {} and {}", a.kind(), b.kind()),
            )),
            (o, a, b) => unimplemented!("{} {} {}", &a, binary.operator, b),
        }
    }

    fn visit_grouping(&mut self, grouping: &Grouping) -> Result<LoxValue, EvaluationError> {
        self.visit_expression(&grouping.inner)
    }

    fn visit_program(&mut self, program: &super::Program) -> Self::Output {
        for statement in &program.statements {
            self.visit_statement(statement)?;
        }

        Ok(LoxValue::Nil)
    }

    fn visit_statement(&mut self, statement: &super::Statement) -> Self::Output {
        match statement {
            super::Statement::Expression(expression) => self.visit_expression(expression),
            super::Statement::PrintStatement(expression) => {
                let result = self.visit_expression(expression)?;
                println!("{result}");
                Ok(LoxValue::Nil)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    // use crate::ast::{Binary, BinaryOperator, Expression, Grouping, Literal, Unary, UnaryOperator};

    // use super::*;

    // #[test]
    // fn test_parenthesis() {
    //     let tree = Binary {
    //         a: Expression::unary(Unary {
    //             operator: UnaryOperator::Minus,
    //             expression: Expression::literal(Literal::Number(123.0)),
    //         }),
    //         b: Expression::grouping(Grouping {
    //             inner: (Expression::Literal(Literal::Number(45.67))),
    //         }),
    //         operator: BinaryOperator::Star,
    //     };

    //     let display_tree = Expression::binary(tree);

    //     let wrapper = ParenWrapper {
    //         inner: &display_tree,
    //     };
    //     let output = wrapper.to_string();

    //     assert_eq!(output, "(* (- 123) (group 45.67))")
    // }
}
