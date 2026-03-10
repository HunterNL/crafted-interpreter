/// expression     → equality ;
/// equality       → comparison ( ( "!=" | "==" ) comparison )* ;
/// comparison     → term ( ( ">" | ">=" | "<" | "<=" ) term )* ;
/// term           → factor ( ( "-" | "+" ) factor )* ;
/// factor         → unary ( ( "/" | "*" ) unary )* ;
/// unary          → ( "!" | "-" ) unary
///                | primary ;
/// primary        → NUMBER | STRING | "true" | "false" | "nil"
//           | "(" expression ")" ;
use crate::{
    ast::{Binary, BinaryOperator, Expression, Grouping, Program, Statement, Unary, UnaryOperator},
    scanner::{Token, TokenKind},
};

#[derive(Debug)]
pub struct Parser<'a> {
    tokens: &'a [Token],
    errors: Vec<ParserError>,
}

#[derive(thiserror::Error, Debug, Clone)]
pub enum ParserError {
    // #[error("unexpected tokecn, was expecting a {expected} but got {got}")]
    #[error(transparent)]
    ExpectFail(#[from] ExpectFail),
    #[error(transparent)]
    UnexpectedToken(#[from] UnexpectedToken),
    #[error(transparent)]
    UnexpecteEndOfFile(#[from] UnexpectedEndOfFile),
}

// macro_rules! binary_impl {
//     ($next_level:ident,$operator_tokens:expr) => {
//         let mut left = self.$next_level();
//         while let Some(operator) = self.matches_any($operator_tokens) {
//             let operator = BinaryOperator::from_token(operator).unwrap();
//             let right = self.$next_level();
//             left = Binary::new(
//                 Expression::binary(left),
//                 Expression::binary(right),
//                 operator,
//             )
//         }
//         left
//     };
// }
// o
//
//

macro_rules! token {
    ("==") => {
        TokenKind::EqualEqual
    };
    ("!=") => {
        TokenKind::BangEqual
    };
    (">") => {
        TokenKind::Greater
    };
    (">=") => {
        TokenKind::GreaterEqual
    };
    ("<") => {
        TokenKind::Less
    };
    ("<=") => {
        TokenKind::LessEqual
    };
    (*) => {
        TokenKind::Star
    };
}

impl<'a> Parser<'a> {
    const TOKENS_EQUALITY: [TokenKind; 2] = [token!("=="), token!("!=")];
    const TOKENS_COMPARISON: [TokenKind; 4] =
        [token!(">"), token!(">="), token!("<"), token!("<=")];
    const TOKENS_TERM: [TokenKind; 2] = [TokenKind::Plus, TokenKind::Minus];
    const TOKENS_FACTOR: [TokenKind; 2] = [TokenKind::Star, TokenKind::Slash];
    const TOKENS_UNARY: [TokenKind; 2] = [TokenKind::Bang, TokenKind::Minus];

    pub fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            errors: vec![],
        }
    }

    pub fn parse(mut self) -> (Option<Program>, Vec<ParserError>) {
        let program = self.program();
        program.as_ref().inspect_err(|e| {
            self.errors.push(e.clone().clone());
        });
        (program.ok(), self.errors)
    }

    pub fn parse_expression(mut self) -> (Option<Expression>, Vec<ParserError>) {
        let expression = self.expression();
        expression.as_ref().inspect_err(|e| {
            self.errors.push(e.clone().clone());
        });
        (expression.ok(), self.errors)
    }

    fn program(&mut self) -> Result<Program, ParserError> {
        let mut program = Program { statements: vec![] };
        while self
            .peek()
            .ok_or(ParserError::UnexpecteEndOfFile(UnexpectedEndOfFile))?
            .kind()
            != &TokenKind::Eof
        {
            program.statements.push(self.statement()?);
        }
        Ok(program)
    }

    fn statement(&mut self) -> Result<Statement, ParserError> {
        let statement = if self.matches(TokenKind::Print) {
            Statement::PrintStatement(self.expression()?)
        } else {
            Statement::Expression(self.expression()?)
        };

        self.expect(&TokenKind::Semicolon)?;
        Ok(statement)
    }

    fn expression(&mut self) -> Result<Expression, ParserError> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.comparison()?;
        while let Some(operator) = self.matches_any(Self::TOKENS_EQUALITY) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.comparison()?;
            left = Expression::binary(Binary::new(left, right, operator));
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.term()?;
        while let Some(operator) = self.matches_any(Self::TOKENS_COMPARISON) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.term()?;
            left = Expression::binary(Binary::new(left, right, operator))
        }
        Ok(left)
    }

    fn term(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.factor()?;
        while let Some(operator) = self.matches_any(Self::TOKENS_TERM) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.factor()?;
            left = Expression::binary(Binary::new(left, right, operator))
        }
        Ok(left)
    }
    fn factor(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.unary()?;

        while let Some(operator) = self.matches_any(Self::TOKENS_FACTOR) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.unary()?;
            left = Expression::binary(Binary::new(left, right, operator));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expression, ParserError> {
        let operator = self.matches_any(Self::TOKENS_UNARY);

        if let Some(operator) = operator {
            let right = self.unary()?;
            Ok(Expression::unary(Unary::new(
                UnaryOperator::from_token(operator.kind().clone()).unwrap(),
                right,
            )))
        } else {
            self.primary()
        }
    }
    fn primary(&mut self) -> Result<Expression, ParserError> {
        let t = self.advance().ok_or(UnexpectedEndOfFile {})?;

        let expresion = match t.kind() {
            TokenKind::LeftParen => {
                let expr = Expression::grouping(Grouping::new(self.expression()?));
                self.expect(&TokenKind::RightParen)?;
                Some(expr)
            }
            TokenKind::Nil => Some(Expression::Literal(crate::ast::Literal::Nil)),
            TokenKind::String(s) => {
                Some(Expression::Literal(crate::ast::Literal::String(s.clone())))
            }
            TokenKind::Number(n) => Some(Expression::Literal(crate::ast::Literal::Number(*n))),
            TokenKind::False => Some(Expression::Literal(crate::ast::Literal::False)),
            TokenKind::True => Some(Expression::Literal(crate::ast::Literal::True)),
            _ => None,
        };

        if expresion.is_none() {
            Err(UnexpectedToken { got: t }.into())
        } else {
            Ok(expresion.unwrap())
        }
    }

    fn matches_any<I: IntoIterator<Item = TokenKind>>(
        &mut self,
        token_options: I,
    ) -> Option<Token> {
        let next_token = self.peek();
        if next_token
            .is_some_and(|next_token| token_options.into_iter().any(|t| &t == next_token.kind()))
        {
            self.advance()
        } else {
            None
        }
    }

    fn matches(&mut self, expected: TokenKind) -> bool {
        let out = self.peek();
        if out.is_some_and(|t| t.kind() == &expected) {
            self.advance().unwrap();
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.first()
    }

    fn advance(&mut self) -> Option<Token> {
        match self.tokens.first() {
            Some(t) => {
                self.tokens = &self.tokens[1..self.tokens.len()];
                Some(t.clone())
            }
            None => None,
        }
    }

    fn expect(&mut self, expected_token: &TokenKind) -> Result<(), ExpectFail> {
        let t = self.advance().expect("not be at end");
        if t.kind() == expected_token {
            Ok(())
        } else {
            Err(ExpectFail {
                expected: expected_token.clone(),
                got: t,
            })
        }
    }
}

#[derive(Debug, thiserror::Error, Clone)]
#[error("Unexpected token: got {0} but expected {expected}",got.kind())]
pub struct ExpectFail {
    expected: TokenKind,
    got: Token,
}

#[derive(Debug, thiserror::Error, Clone)]
#[error("Unexpected token: {0}",got.kind())]
pub struct UnexpectedToken {
    got: Token,
}

#[derive(Debug, thiserror::Error, Clone)]
#[error("Unexpected end of file")]
pub struct UnexpectedEndOfFile;
