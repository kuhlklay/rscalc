use crate::units::{self, Quantity};

use rust_decimal::prelude::*;

#[derive(Debug, Clone)]
pub enum Token {
    Number(f64),
    NumberWithUnit(f64, String),
    Ident(String),

    UnitSuffix(String),

    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    Equal,
    ArrowUnit(String),

    Not, // !
    Less,
    LessEq,
    Greater,
    GreaterEq,
    EqEq,
    NotEq,
    And,
    Or,

    EOF,
}

#[derive(Debug)]
pub enum Expr {
    Number(f64),
    Quantity(Quantity),
    Var(String),
    AttachUnit {
        expr: Box<Expr>,
        target_unit_str: String,
    },
    Unary {
        op: char,
        rhs: Box<Expr>,
    },
    Binary {
        op: String,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Assign {
        name: String,
        expr: Box<Expr>,
    },
    Convert {
        expr: Box<Expr>,
        target_unit_str: String,
    },
}

#[derive(Clone)]
pub struct Parser {
    pub tokens: Vec<Token>,
    pub pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::EOF)
    }
    pub fn bump(&mut self) -> &Token {
        let pos = self.pos;
        self.pos += 1;
        &self.tokens[pos]
    }

    pub fn parse(&mut self) -> Result<Expr, String> {
        // assignment?
        if let Token::Ident(name) = self.peek().clone()
            && let Some(Token::Equal) = self.tokens.get(self.pos + 1)
        {
            self.bump();
            self.bump();
            let expr = self.parse_expr()?;
            return Ok(Expr::Assign {
                name,
                expr: Box::new(expr),
            });
        }
        self.parse_expr()
    }

    pub fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_cmp()?;
        loop {
            match self.peek() {
                Token::ArrowUnit(_) => {
                    if let Token::ArrowUnit(u) = self.bump().clone() {
                        node = Expr::Convert {
                            expr: Box::new(node),
                            target_unit_str: u,
                        };
                    }
                }
                Token::UnitSuffix(_) => {
                    if let Token::UnitSuffix(u) = self.bump().clone() {
                        node = Expr::AttachUnit {
                            expr: Box::new(node),
                            target_unit_str: u,
                        };
                    }
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_postfix(&mut self, mut node: Expr) -> Result<Expr, String> {
        loop {
            match self.peek() {
                Token::ArrowUnit(_) => {
                    if let Token::ArrowUnit(u) = self.bump().clone() {
                        node = Expr::Convert {
                            expr: Box::new(node),
                            target_unit_str: u,
                        };
                    }
                }
                Token::UnitSuffix(_) => {
                    if let Token::UnitSuffix(u) = self.bump().clone() {
                        node = Expr::AttachUnit {
                            expr: Box::new(node),
                            target_unit_str: u,
                        };
                    }
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_add_sub(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_mul_div()?;
        loop {
            match self.peek() {
                Token::Plus => {
                    self.bump();
                    let rhs = self.parse_mul_div()?;
                    node = Expr::Binary {
                        op: "+".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    };
                }
                Token::Minus => {
                    self.bump();
                    let rhs = self.parse_mul_div()?;
                    node = Expr::Binary {
                        op: "-".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    };
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_mul_div(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_pow()?;
        loop {
            match self.peek() {
                Token::Star => {
                    self.bump();
                    let rhs = self.parse_pow()?;
                    node = Expr::Binary {
                        op: "*".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    };
                }
                Token::Slash => {
                    self.bump();
                    let rhs = self.parse_pow()?;
                    node = Expr::Binary {
                        op: "/".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    };
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_pow(&mut self) -> Result<Expr, String> {
        let left = self.parse_unary()?;
        if let Token::Caret = self.peek() {
            self.bump();
            let right = self.parse_pow()?;
            Ok(Expr::Binary {
                op: "^".into(),
                lhs: Box::new(left),
                rhs: Box::new(right),
            })
        } else {
            Ok(left)
        }
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        let node = match self.peek() {
            Token::Plus => {
                self.bump();
                Expr::Unary {
                    op: '+',
                    rhs: Box::new(self.parse_unary()?),
                }
            }
            Token::Minus => {
                self.bump();
                Expr::Unary {
                    op: '-',
                    rhs: Box::new(self.parse_unary()?),
                }
            }
            _ => self.parse_primary()?,
        };
        self.parse_postfix(node)
    }

    fn parse_cmp(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_add_sub()?;
        loop {
            node = match self.peek() {
                Token::Less => {
                    self.bump();
                    let rhs = self.parse_add_sub()?;
                    Expr::Binary {
                        op: "<".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    }
                }
                Token::LessEq => {
                    self.bump();
                    let rhs = self.parse_add_sub()?;
                    Expr::Binary {
                        op: "<=".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    }
                }
                Token::Greater => {
                    self.bump();
                    let rhs = self.parse_add_sub()?;
                    Expr::Binary {
                        op: ">".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    }
                }
                Token::GreaterEq => {
                    self.bump();
                    let rhs = self.parse_add_sub()?;
                    Expr::Binary {
                        op: ">=".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    }
                }
                Token::EqEq => {
                    self.bump();
                    let rhs = self.parse_add_sub()?;
                    Expr::Binary {
                        op: "==".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    }
                }
                Token::NotEq => {
                    self.bump();
                    let rhs = self.parse_add_sub()?;
                    Expr::Binary {
                        op: "!=".into(),
                        lhs: Box::new(node),
                        rhs: Box::new(rhs),
                    }
                }
                _ => break,
            };
        }
        Ok(node)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.bump().clone() {
            Token::Number(n) => Ok(Expr::Number(n)),
            Token::NumberWithUnit(n, u) => Ok(Expr::Quantity(Quantity {
                value: Decimal::from_f64(n).unwrap_or(Decimal::ZERO),
                unit: units::unit_definitions()
                    .get(&u)
                    .ok_or_else(|| format!("Unknown unit '{}'", u))?
                    .clone(),
            })),
            Token::Ident(name) => {
                if let Token::LParen = self.peek() {
                    self.bump();
                    let mut args = Vec::new();
                    if let Token::RParen = self.peek() {
                        self.bump();
                    } else {
                        loop {
                            args.push(self.parse_expr()?);
                            match self.peek() {
                                Token::Comma => {
                                    self.bump();
                                    continue;
                                }
                                Token::RParen => {
                                    self.bump();
                                    break;
                                }
                                _ => return Err("Expected ',' or ')'".into()),
                            }
                        }
                    }
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Token::LParen => {
                let e = self.parse_expr()?;
                if let Token::RParen = self.bump() {
                    Ok(e)
                } else {
                    Err("Expected ')'".into())
                }
            }
            other => Err(format!("Unexpected token: {:?}", other)),
        }
    }
}
