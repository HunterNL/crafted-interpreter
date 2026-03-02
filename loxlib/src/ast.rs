mod display;
mod parenthesize;

#[derive(Debug, Clone)]
pub enum Node {
    Expression(Expression),
}

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub enum Literal {
    Number(f64),
    String(String),
    True,
    False,
    Nil,
}

#[derive(Debug, Clone)]
pub struct Grouping {
    inner: Expression,
}

#[derive(Debug, Clone)]
pub struct Unary {
    operator: UnaryOperator,
    expression: Expression,
}

#[derive(Debug, Clone)]
pub enum UnaryOperator {
    Minus,
    Bang,
}

#[derive(Debug, Clone)]
pub struct Binary {
    a: Expression,
    b: Expression,
    operator: Operator,
}

#[derive(Debug, Clone)]
pub enum Operator {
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
