mod expression;
mod mnemonics;
mod register;
mod statement;

use std::collections::HashMap;

use crate::error::*;
use crate::parser::mnemonics::*;
use crate::parser::register::REGISTER;
use crate::parser::statement::*;
use crate::tokenizer::token::*;

#[derive(Debug, PartialEq)]
pub struct Parser {
    pub tokens: Vec<Token>,

    pub output: Vec<Statement>,

    pub recent_token: Vec<Token>,

    pub index: usize,

    pub state: StatementState,

    pub label_id: usize,

    pub statement_index: usize,

    pub labels: HashMap<String, usize>,

    pub body: BodyType,
}

impl Parser {
    pub fn parse(mut self) -> Result<(Vec<Statement>, HashMap<String, usize>), AsError> {
        while self.peek(0).is_some() {
            self.handle_token()?;
        }

        Ok((self.output, self.labels))
    }
}

impl Parser {
    pub fn handle_token(&mut self) -> Result<(), AsError> {
        let token = self.peek(0).unwrap();

        match &token.token {
            TokenType::Name(_) => {
                self.handle_name()?;
            }
            TokenType::Punct(_) => {
                todo!();
            }
            TokenType::Number(_) => {
                todo!();
            }
            TokenType::String(_) => {
                todo!();
            }
            TokenType::Comment(_) => {
                todo!();
            }
            TokenType::End(_) => {
                self.handle_end()?;
            }
        }

        Ok(())
    }

    pub fn handle_name(&mut self) -> Result<(), AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;
        let name = if let TokenType::Name(name) = &token.token {
            name
        } else {
            panic!()
        };

        match self.state {
            StatementState::StatementHead => {
                if matches!(self.peek(0), Some(token) if matches!(&token.token, TokenType::Name(_)))
                    && matches!(self.peek(1), Some(token) if matches!(&token.token, TokenType::Punct(punct) if punct == ":"))
                {
                    self.handle_labels()?;
                } else if matches!(self.peek(0), Some(token) if matches!(&token.token, TokenType::Name(_)))
                    && matches!(self.peek(1), Some(token) if matches!(&token.token, TokenType::Punct(punct) if punct == "="))
                {
                    todo!()
                } else {
                    self.handle_body_name(name)?;
                }
            }
            StatementState::ExpectBody => {
                if matches!(self.peek(0), Some(token) if matches!(&token.token, TokenType::Name(_)))
                    && matches!(self.peek(1), Some(token) if matches!(&token.token, TokenType::Punct(punct) if punct == "="))
                {
                    todo!()
                } else {
                    self.handle_body_name(name)?;
                }
            }
            StatementState::ExpectEnd => {
                return Err(AsError {
                    error_type: ErrorType::None,
                    location: ErrorLocation::Tokenizer,
                    line,
                    col,
                    message: "문장 끝이 와야 함. name이 올 수 없음".to_string(),
                });
            }
        }

        Ok(())
    }

    pub fn handle_sized_mnemonics(&mut self, mnemonics: &str) -> Result<(), AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;

        match mnemonics {
            "movb" => {
                self.advance(1);
                self.body = BodyType::Ins(Instruction::MovB(TransferOperands(
                    self.handle_transfer_operand()?,
                )));
            }
            "movw" => {
                self.advance(1);
                self.body = BodyType::Ins(Instruction::MovW(TransferOperands(
                    self.handle_transfer_operand()?,
                )));
            }
            "movl" => {
                self.advance(1);
                self.body = BodyType::Ins(Instruction::MovL(TransferOperands(
                    self.handle_transfer_operand()?,
                )));
            }
            "movq" => {
                self.advance(1);
                self.body = BodyType::Ins(Instruction::MovQ(TransferOperands(
                    self.handle_transfer_operand()?,
                )));
            }
            _ => {
                todo!()
            }
        }

        Ok(())
    }

    pub fn handle_transfer_operand(&mut self) -> Result<(Operand, Operand), AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;

        match &token.token {
            TokenType::Punct(p) if p == "%" => {
                self.advance(1);
                let first = self.handle_register()?;

                match self.peek(0) {
                    Some(token) if matches!(&token.token, TokenType::Punct(p) if p == ",") => {
                        self.advance(1);
                        match self.peek(0) {
                            Some(token) => match &token.token {
                                TokenType::Punct(p) if p == "%" => {
                                    self.advance(1);
                                    Ok((first, self.handle_register()?))
                                }
                                TokenType::Punct(p)
                                    if p == "+" || p == "-" || p == "~" || p == "!" =>
                                {
                                    Ok((first, self.handle_memory()?))
                                }
                                TokenType::Name(_) | TokenType::Number(_) => {
                                    Ok((first, self.handle_memory()?))
                                }
                                _ => Err(AsError {
                                    error_type: ErrorType::None,
                                    location: ErrorLocation::Parser,
                                    line,
                                    col,
                                    message: "잘못된 토큰".to_string(),
                                }),
                            },
                            None => Err(AsError {
                                error_type: ErrorType::None,
                                location: ErrorLocation::Parser,
                                line,
                                col,
                                message: ",뒤에 operand없음".to_string(),
                            }),
                        }
                    }
                    None | Some(_) => Err(AsError {
                        error_type: ErrorType::None,
                        location: ErrorLocation::Parser,
                        line,
                        col,
                        message: "두번째 operand필요".to_string(),
                    }),
                }
            }
            TokenType::Punct(p) if p == "$" => {
                todo!();
            }
            _ => {
                todo!();
            }
        }
    }

    pub fn handle_memory(&mut self) -> Result<Operand, AsError> {
        todo!()
    }

    pub fn handle_register(&mut self) -> Result<Operand, AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;

        match &token.token {
            TokenType::Name(s) if s.eq_ignore_ascii_case("al") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Al)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("cl") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Cl)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("dl") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Dl)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("bl") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Bl)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("spl") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Spl)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("bpl") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Bpl)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("sil") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Sil)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("dil") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Dil)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("ah") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Ah)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("ch") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Ch)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("dh") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Dh)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("bh") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Low(LowReg::Bh)))
            }

            TokenType::Name(s) if s.eq_ignore_ascii_case("ax") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Ax)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("cx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Cx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("dx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Dx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("bx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Bx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("sp") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Sp)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("bp") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Bp)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("si") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Si)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("di") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Word(WordReg::Di)))
            }

            TokenType::Name(s) if s.eq_ignore_ascii_case("eax") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Eax)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("ecx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Ecx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("edx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Edx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("ebx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Ebx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("esp") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Esp)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("ebp") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Ebp)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("esi") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Esi)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("edi") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::DWord(DWordReg::Edi)))
            }

            TokenType::Name(s) if s.eq_ignore_ascii_case("rax") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rax)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("rcx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rcx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("rdx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rdx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("rbx") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rbx)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("rsp") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rsp)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("rbp") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rbp)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("rsi") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rsi)))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("rdi") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::QWord(QWordReg::Rdi)))
            }

            TokenType::Name(s) if s.eq_ignore_ascii_case("r8") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 8,
                    suffix: ExtSuffix::None,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r9") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 9,
                    suffix: ExtSuffix::None,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r10") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 10,
                    suffix: ExtSuffix::None,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r11") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 11,
                    suffix: ExtSuffix::None,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r12") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 12,
                    suffix: ExtSuffix::None,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r13") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 13,
                    suffix: ExtSuffix::None,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r14") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 14,
                    suffix: ExtSuffix::None,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r15") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 15,
                    suffix: ExtSuffix::None,
                })))
            }

            TokenType::Name(s) if s.eq_ignore_ascii_case("r8b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 8,
                    suffix: ExtSuffix::B,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r9b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 9,
                    suffix: ExtSuffix::B,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r10b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 10,
                    suffix: ExtSuffix::B,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r11b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 11,
                    suffix: ExtSuffix::B,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r12b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 12,
                    suffix: ExtSuffix::B,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r13b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 13,
                    suffix: ExtSuffix::B,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r14b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 14,
                    suffix: ExtSuffix::B,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r15b") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 15,
                    suffix: ExtSuffix::B,
                })))
            }

            TokenType::Name(s) if s.eq_ignore_ascii_case("r8w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 8,
                    suffix: ExtSuffix::W,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r9w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 9,
                    suffix: ExtSuffix::W,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r10w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 10,
                    suffix: ExtSuffix::W,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r11w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 11,
                    suffix: ExtSuffix::W,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r12w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 12,
                    suffix: ExtSuffix::W,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r13w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 13,
                    suffix: ExtSuffix::W,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r14w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 14,
                    suffix: ExtSuffix::W,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r15w") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 15,
                    suffix: ExtSuffix::W,
                })))
            }

            TokenType::Name(s) if s.eq_ignore_ascii_case("r8d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 8,
                    suffix: ExtSuffix::D,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r9d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 9,
                    suffix: ExtSuffix::D,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r10d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 10,
                    suffix: ExtSuffix::D,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r11d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 11,
                    suffix: ExtSuffix::D,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r12d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 12,
                    suffix: ExtSuffix::D,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r13d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 13,
                    suffix: ExtSuffix::D,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r14d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 14,
                    suffix: ExtSuffix::D,
                })))
            }
            TokenType::Name(s) if s.eq_ignore_ascii_case("r15d") => {
                self.advance(1);
                Ok(Operand::Reg(RegisterType::Ext(ExtReg {
                    number: 15,
                    suffix: ExtSuffix::D,
                })))
            }

            _ => Err(AsError {
                error_type: ErrorType::None,
                location: ErrorLocation::Parser,
                line,
                col,
                message: "잘못된 register 이름".to_string(),
            }),
        }
    }

    pub fn handle_fixed_mnemonics(&mut self, mnemonics: &str) -> Result<(), AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;

        match mnemonics {
            "nop" => {
                self.body = BodyType::Ins(Instruction::Nop);
                self.advance(1);
            }
            _ => {
                todo!()
            }
        }

        Ok(())
    }

    pub fn handle_body_name(&mut self, name: &str) -> Result<(), AsError> {
        let token = self.peek(0).unwrap().clone();
        let line = token.line;
        let col = token.col;

        if SIZED_MNEMONIC.contains(&&name.to_ascii_lowercase()[..]) {
            self.handle_sized_mnemonics(&name.to_ascii_lowercase()[..])?;
        } else if FIXED_MNEMONIC.contains(&&name.to_ascii_lowercase()[..]) {
            self.handle_fixed_mnemonics(&name.to_ascii_lowercase())?;
        }

        Ok(())
    }

    pub fn handle_labels(&mut self) -> Result<(), AsError> {
        while matches!(self.peek(0), Some(token) if matches!(&token.token, TokenType::Name(_)))
            && matches!(self.peek(1), Some(token) if matches!(&token.token, TokenType::Punct(punct) if punct == ":"))
        {
            let token = self.peek(0).unwrap();
            let line = token.line;
            let col = token.col;
            let name = if let TokenType::Name(name) = &token.token {
                name.clone()
            } else {
                panic!()
            };
            if self.is_new_ident(&name) {
                self.labels
                    .insert(name.clone(), self.statement_index);
                self.label_id += 1;
                self.advance(2);
            } else {
                return Err(AsError {
                    error_type: ErrorType::None,
                    location: ErrorLocation::Parser,
                    line,
                    col,
                    message: "이미 사용중인 라벨 혹은 값".to_string(),
                });
            }
        }

        self.state = StatementState::ExpectBody;

        Ok(())
    }

    pub fn handle_end(&mut self) -> Result<(), AsError> {
        let body = std::mem::replace(&mut self.body, BodyType::Non);

        self.output
            .push(Statement(body));
        self.statement_index += 1;
        self.state = StatementState::StatementHead;

        self.advance(1);

        Ok(())
    }
}

impl Parser {
    pub fn from(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            output: Vec::new(),
            recent_token: Vec::new(),
            index: 0,
            state: StatementState::StatementHead,
            label_id: 0,
            statement_index: 0,
            labels: HashMap::new(),
            body: BodyType::Non,
        }
    }

    pub fn peek(&self, displacement: isize) -> Option<&Token> {
        self.tokens.get(
            self.index
                .saturating_add_signed(displacement),
        )
    }

    pub fn advance(&mut self, displacement: isize) {
        self.index = self
            .index
            .saturating_add_signed(displacement);
    }

    pub fn is_new_ident(&self, str: &str) -> bool {
        !self.labels.contains_key(str)
    }
}

pub fn is_register_name(str: &str) -> bool {
    REGISTER.contains(&&str.to_ascii_lowercase()[..])
}
