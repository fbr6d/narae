use crate::{error::*, parser::*, tokenizer::token::TokenType};

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    Term(Box<Term>),
    Calc(BinOp, Box<Expression>, Box<Expression>),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Term {
    IntLiteral(u64),
    NumRef(u64, Direction),
    SymRef(String),
    CurrentLocation,
    Unary(UnaryOp, Box<Term>),
    GroupedExpr(Box<Expression>),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Direction {
    B,
    F,
}

#[derive(Debug, PartialEq, Clone)]
pub enum UnaryOp {
    Negative,
    Positive,
    BitNot,
    LogicNot,
}

#[derive(Debug, PartialEq, Clone)]
pub enum BinOp {
    Mul,
    Div,
    Mod,
    LShift,
    RShift,

    BitAnd,
    BitXor,
    BitOr,

    Plus,
    Minus,

    Eq,
    NotEq,
    Greater,
    GreaterEq,
    Less,
    LessEq,

    LogicAnd,
    LogicOr,

    None,
}

pub static OP_1: [&str; 5] = ["*", "/", "%", "<<", ">>"];
pub static OP_2: [&str; 3] = ["&", "^", "|"];
pub static OP_3: [&str; 2] = ["+", "-"];
pub static OP_4: [&str; 6] = ["==", "!=", "<", "<=", ">", ">="];
pub static OP_5: [&str; 1] = ["&&"];
pub static OP_6: [&str; 1] = ["||"];

pub fn punct_to_floor(str: &str) -> usize {
    if OP_1.contains(&str) {
        1
    } else if OP_2.contains(&str) {
        2
    } else if OP_3.contains(&str) {
        3
    } else if OP_4.contains(&str) {
        4
    } else if OP_5.contains(&str) {
        5
    } else if OP_6.contains(&str) {
        6
    } else {
        7
    }
}

pub fn punct_to_enum(str: &str) -> BinOp {
    match str {
        "*" => BinOp::Mul,
        "/" => BinOp::Div,
        "%" => BinOp::Mod,
        "<<" => BinOp::LShift,
        ">>" => BinOp::RShift,
        "&" => BinOp::BitAnd,
        "^" => BinOp::BitXor,
        "|" => BinOp::BitOr,
        "+" => BinOp::Plus,
        "-" => BinOp::Minus,
        "==" => BinOp::Eq,
        "!=" => BinOp::NotEq,
        "<" => BinOp::Less,
        "<=" => BinOp::LessEq,
        ">" => BinOp::Greater,
        ">=" => BinOp::GreaterEq,
        "&&" => BinOp::LogicAnd,
        "||" => BinOp::LogicOr,
        _ => BinOp::None,
    }
}

impl Parser {
    pub fn handle_expression(&mut self) -> Result<Box<Expression>, AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;

        let mut expr_vec = Vec::new();
        let mut binop_vec: Vec<String> = Vec::new();

        loop {
            expr_vec.push(Box::new(Expression::Term(self.handle_term()?)));

            if let Some(token) = self.peek(0)
                && let TokenType::Punct(op1) = &token.token
                && (punct_to_floor(op1) != 7)
            {
                while let Some(op2) = binop_vec.last()
                    && punct_to_floor(op1) >= punct_to_floor(op2)
                {
                    let op2 = binop_vec.pop().unwrap();
                    let right = if let Some(expr) = expr_vec.pop() {
                        expr
                    } else {
                        return Err(AsError {
                            error_type: ErrorType::None,
                            location: ErrorLocation::Parser,
                            line,
                            col,
                            message: "오른쪽 연산자 없음".to_string(),
                        });
                    };
                    let left = if let Some(expr) = expr_vec.pop() {
                        expr
                    } else {
                        return Err(AsError {
                            error_type: ErrorType::None,
                            location: ErrorLocation::Parser,
                            line,
                            col,
                            message: "왼쪽 연산자 없음".to_string(),
                        });
                    };
                    expr_vec.push(Box::new(Expression::Calc(punct_to_enum(&op2), left, right)));
                }
                binop_vec.push(op1.clone());
                self.advance(1);
            } else {
                break;
            }
        }

        while let Some(op) = binop_vec.pop() {
            let right = if let Some(expr) = expr_vec.pop() {
                expr
            } else {
                return Err(AsError {
                    error_type: ErrorType::None,
                    location: ErrorLocation::Parser,
                    line,
                    col,
                    message: "오른쪽 연산자 없음".to_string(),
                });
            };
            let left = if let Some(expr) = expr_vec.pop() {
                expr
            } else {
                return Err(AsError {
                    error_type: ErrorType::None,
                    location: ErrorLocation::Parser,
                    line,
                    col,
                    message: "왼쪽 연산자 없음".to_string(),
                });
            };
            expr_vec.push(Box::new(Expression::Calc(punct_to_enum(&op), left, right)));
        }

        Ok(expr_vec.pop().unwrap())
    }

    pub fn handle_term(&mut self) -> Result<Box<Term>, AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;

        match &token.token {
            TokenType::Number(num) => {
                if !num.starts_with("0x")
                    && !num.starts_with("0X")
                    && (num.ends_with("f") || num.ends_with("b"))
                {
                    if num.ends_with("f") {
                        let number = num
                            .trim_suffix("f")
                            .parse::<u64>()
                            .unwrap();
                        self.advance(1);
                        Ok(Box::new(Term::NumRef(number, Direction::F)))
                    } else {
                        let number = num
                            .trim_suffix("b")
                            .parse::<u64>()
                            .unwrap();
                        self.advance(1);
                        Ok(Box::new(Term::NumRef(number, Direction::B)))
                    }
                } else {
                    if num.starts_with("0x") {
                        let number = u64::from_str_radix(num.trim_prefix("0x"), 16).unwrap();
                        self.advance(1);
                        Ok(Box::new(Term::IntLiteral(number)))
                    } else if num.starts_with("0X") {
                        let number = u64::from_str_radix(num.trim_prefix("0X"), 16).unwrap();
                        self.advance(1);
                        Ok(Box::new(Term::IntLiteral(number)))
                    } else {
                        let number = num.parse::<u64>().unwrap();
                        self.advance(1);
                        Ok(Box::new(Term::IntLiteral(number)))
                    }
                }
            }
            TokenType::Name(name) => {
                if name == "." {
                    self.advance(1);
                    Ok(Box::new(Term::CurrentLocation))
                } else {
                    self.advance(1);
                    Ok(Box::new(Term::SymRef(name.clone())))
                }
            }
            TokenType::Punct(punct) => {
                if punct == "+" {
                    self.advance(1);
                    Ok(Box::new(Term::Unary(
                        UnaryOp::Positive,
                        self.handle_term()?,
                    )))
                } else if punct == "-" {
                    self.advance(1);
                    Ok(Box::new(Term::Unary(
                        UnaryOp::Negative,
                        self.handle_term()?,
                    )))
                } else if punct == "~" {
                    self.advance(1);
                    Ok(Box::new(Term::Unary(UnaryOp::BitNot, self.handle_term()?)))
                } else if punct == "!" {
                    self.advance(1);
                    Ok(Box::new(Term::Unary(
                        UnaryOp::LogicNot,
                        self.handle_term()?,
                    )))
                } else if punct == "(" {
                    self.advance(1);
                    let out = Ok(Box::new(Term::GroupedExpr(self.handle_expression()?)));
                    if let Some(token) = self.peek(0)
                        && let TokenType::Punct(p) = &token.token
                    {
                        if p == ")" {
                            self.advance(1);
                            out
                        } else {
                            Err(AsError {
                                error_type: ErrorType::None,
                                location: ErrorLocation::Parser,
                                line,
                                col,
                                message: "(  안 닫힘".to_string(),
                            })
                        }
                    } else {
                        Err(AsError {
                            error_type: ErrorType::None,
                            location: ErrorLocation::Parser,
                            line,
                            col,
                            message: "(  안 닫힘".to_string(),
                        })
                    }
                } else {
                    Err(AsError {
                        error_type: ErrorType::None,
                        location: ErrorLocation::Parser,
                        line,
                        col,
                        message: "term 파싱 오류 알 수 없는 unary_op".to_string(),
                    })
                }
            }
            _ => Err(AsError {
                error_type: ErrorType::None,
                location: ErrorLocation::Parser,
                line,
                col,
                message: "term 파싱 오류 잘못된 토큰".to_string(),
            }),
        }
    }
}
