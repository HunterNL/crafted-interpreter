use crate::scanner::TokenKind;

mod display;
mod parenthesize;
mod print;

pub use print::expression_to_string;

/// Grammer:
///
/// expression     → literal
///                | unary
///                | binary
///                | grouping ;
///
/// literal        → NUMBER | STRING | "true" | "false" | "nil" ;
/// grouping       → "(" expression ")" ;
/// unary          → ( "-" | "!" ) expression ;
/// binary         → expression operator expression ;
/// operator       → "==" | "!=" | "<" | "<=" | ">" | ">="
///                | "+"  | "-"  | "*" | "/" ;
#[derive(Debug, Clone)]
pub enum Node {
    Expression(Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(Literal),
    Unary(Box<Unary>),
    Binary(Box<Binary>),
    Grouping(Box<Grouping>),
}

impl Expression {
    pub fn literal(l: Literal) -> Self {
        Self::Literal(l)
    }

    pub fn unary(u: Unary) -> Self {
        Self::Unary(Box::new(u))
    }
    pub fn binary(b: Binary) -> Self {
        Self::Binary(Box::new(b))
    }
    pub fn grouping(g: Grouping) -> Self {
        Self::Grouping(Box::new(g))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Number(f64),
    String(String),
    True,
    False,
    Nil,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grouping {
    inner: Expression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unary {
    operator: UnaryOperator,
    expression: Expression,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOperator {
    Minus,
    Bang,
}

impl UnaryOperator {
    pub fn from_token(t: TokenKind) -> Result<UnaryOperator, ()> {
        match t {
            TokenKind::Minus => Ok(UnaryOperator::Minus),
            TokenKind::Bang => Ok(UnaryOperator::Bang),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Binary {
    a: Expression,
    b: Expression,
    operator: BinaryOperator,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOperator {
    EqualEqual,
    NotEqual,
    LessThan,
    LessThanEqual,
    GreatherThan,
    GreatherThanEqual,
    Plus,
    Minus,
    Star,
    Slash,
}

impl BinaryOperator {
    pub fn from_token(t: &TokenKind) -> Result<BinaryOperator, ()> {
        match t {
            TokenKind::Minus => Ok(BinaryOperator::Minus),
            TokenKind::Plus => Ok(BinaryOperator::Plus),
            TokenKind::Slash => Ok(BinaryOperator::Slash),
            TokenKind::Star => Ok(BinaryOperator::Star),
            TokenKind::BangEqual => Ok(BinaryOperator::NotEqual),
            TokenKind::EqualEqual => Ok(BinaryOperator::EqualEqual),
            TokenKind::Greater => Ok(BinaryOperator::GreatherThan),
            TokenKind::GreaterEqual => Ok(BinaryOperator::GreatherThanEqual),
            TokenKind::Less => Ok(BinaryOperator::LessThan),
            TokenKind::LessEqual => Ok(BinaryOperator::LessThanEqual),
            _ => Err(()),
        }
    }
}

pub trait Visitor {
    type Output;
    fn visit_expression(&mut self, expr: &Expression) -> Self::Output;
    fn visit_literal(&mut self, literal: &Literal) -> Self::Output;
    fn visit_unary(&mut self, unary: &Unary) -> Self::Output;
    fn visit_binary(&mut self, binary: &Binary) -> Self::Output;
    fn visit_grouping(&mut self, grouping: &Grouping) -> Self::Output;
}
// pub trait VisitorMut: Visitor {
//     fn visit_expression_mut(&mut self, expr: &mut Expression);
//     fn visit_literal_mut(&mut self, literal: &mut Literal);
//     fn visit_unary_mut(&mut self, unary: &mut Unary);
//     fn visit_binary_mut(&mut self, binary: &mut Binary);
//     fn visit_grouping_mut(&mut self, grouping: &mut Grouping);
// }

impl Expression {
    pub fn accept<V: Visitor>(&self, visitor: &mut V) -> V::Output {
        visitor.visit_expression(self)
    }
}

impl Literal {
    pub fn accept<V: Visitor>(&self, visitor: &mut V) -> V::Output {
        visitor.visit_literal(self)
    }
}

impl Unary {
    pub fn new(operator: UnaryOperator, expression: Expression) -> Self {
        Self {
            operator,
            expression,
        }
    }

    pub fn accept<V: Visitor>(&self, visitor: &mut V) -> V::Output {
        visitor.visit_unary(self)
    }
}

impl Binary {
    pub fn new(a: Expression, b: Expression, operator: BinaryOperator) -> Self {
        Self { a, b, operator }
    }

    pub fn accept<V: Visitor>(&self, visitor: &mut V) -> V::Output {
        visitor.visit_binary(self)
    }
}

impl Grouping {
    pub fn new(inner: Expression) -> Self {
        Self { inner }
    }

    pub fn accept<V: Visitor>(&self, visitor: &mut V) -> V::Output {
        visitor.visit_grouping(self)
    }
}
