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
    ast::{Binary, BinaryOperator, Expression, Grouping, Unary, UnaryOperator},
    scanner::{Token, TokenKind},
};

#[derive(Debug)]
pub struct Parser<'a> {
    tokens: &'a [Token],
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

    pub fn new(tokens: &'a [Token]) -> Parser<'a> {
        Self { tokens }
    }

    pub fn parse(mut self) -> Option<Expression> {
        self.expression()
    }

    fn expression(&mut self) -> Option<Expression> {
        self.equality()
    }

    fn equality(&mut self) -> Option<Expression> {
        let mut left = self.comparison()?;
        while let Some(operator) = self.matches_any(Self::TOKENS_EQUALITY) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.comparison()?;
            left = Expression::binary(Binary::new(left, right, operator));
        }
        Some(left)
    }

    fn comparison(&mut self) -> Option<Expression> {
        let mut left = self.term()?;
        while let Some(operator) = self.matches_any(Self::TOKENS_COMPARISON) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.term()?;
            left = Expression::binary(Binary::new(left, right, operator))
        }
        Some(left)
    }

    fn term(&mut self) -> Option<Expression> {
        let mut left = self.factor()?;
        while let Some(operator) = self.matches_any(Self::TOKENS_TERM) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.factor()?;
            left = Expression::binary(Binary::new(left, right, operator))
        }
        Some(left)
    }
    fn factor(&mut self) -> Option<Expression> {
        let mut left = self.unary()?;

        while let Some(operator) = self.matches_any(Self::TOKENS_FACTOR) {
            let operator = BinaryOperator::from_token(operator.kind()).unwrap();
            let right = self.unary()?;
            left = Expression::binary(Binary::new(left, right, operator));
        }
        Some(left)
    }

    fn unary(&mut self) -> Option<Expression> {
        let operator = self.matches_any(Self::TOKENS_UNARY);

        if let Some(operator) = operator {
            let right = self.unary()?;
            Some(Expression::unary(Unary::new(
                UnaryOperator::from_token(operator.kind().clone()).unwrap(),
                right,
            )))
        } else {
            self.primary()
        }
    }
    fn primary(&mut self) -> Option<Expression> {
        let t = self.advance()?;

        match t.kind() {
            TokenKind::LeftParen => {
                let expr = Expression::grouping(Grouping::new(self.expression()?));
                self.expect(&TokenKind::RightParen);
                Some(expr)
            }
            TokenKind::Nil => Some(Expression::Literal(crate::ast::Literal::Nil)),
            TokenKind::String(s) => {
                Some(Expression::Literal(crate::ast::Literal::String(s.clone())))
            }
            TokenKind::Number(n) => {
                Some(Expression::Literal(crate::ast::Literal::Number(n.clone())))
            }
            TokenKind::False => Some(Expression::Literal(crate::ast::Literal::False)),
            TokenKind::True => Some(Expression::Literal(crate::ast::Literal::True)),
            _ => Some(todo!("primary fallthrough")),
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

    fn expect(&mut self, expected_token: &TokenKind) {
        let t = self.advance().expect("not be at end");
        if t.kind() != expected_token {
            panic!("expected {expected_token:?} got {:?}", t)
        }
    }
}
