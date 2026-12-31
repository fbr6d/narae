mod token;

use token::*;

use crate::error::*;

#[derive(Debug, PartialEq)]
pub enum LineState {
    None,
    LineHead,
}

#[derive(Debug, PartialEq)]
pub struct Tokenizer {
    origianl: Vec<char>,

    output: Vec<Token>,

    index: usize,

    space_before: bool,

    line_state: LineState,

    line: usize,
    col: usize,
}

impl Tokenizer {
    pub fn from(string: String) -> Self {
        Self {
            origianl: string.chars().collect(),

            output: Vec::new(),

            index: 0,

            space_before: false,

            line_state: LineState::LineHead,

            line: 1,
            col: 1,
        }
    }

    pub fn tokenize(&mut self) -> Result<&Vec<Token>, AsError> {
        while let Some(chr) = self.peek(0) {
            match chr {
                'A'..='Z' | 'a'..='z' | '_' | '.' => {
                    self.handle_name()?;
                    if self.line_state == LineState::LineHead {
                        self.line_state = LineState::None;
                    }
                }
                ':' | ',' | '(' | ')' | '%' | '$' | '@' | '=' | '+' | '-' | '*' | '/' | '~'
                | '^' | '&' | '|' | '<' | '>' | '!' => {
                    self.handle_punct()?;
                    if self.line_state == LineState::LineHead {
                        self.line_state = LineState::None;
                    }
                }
                '#' => {
                    self.handle_comment()?;
                    if self.line_state == LineState::LineHead {
                        self.line_state = LineState::None;
                    }
                }
                '\n' | ';' | '\r' => {
                    self.handle_end()?;
                    if chr == '\t' && self.line_state == LineState::LineHead {
                        self.line_state = LineState::None;
                    }
                    if chr == '\n' || self.start_with("\r\n") {
                        self.line_state = LineState::LineHead;
                    }
                }
                '0'..='9' => {
                    self.handle_number()?;
                    if self.line_state == LineState::LineHead {
                        self.line_state = LineState::None;
                    }
                }

                _ => (),
            }
        }

        if !matches!(self.output.last(), Some(token) if matches!(token.token, TokenType::End(_))) {
            let line = self.line;
            let col = self.col;
            let space_before = self.space_before;
            self.output.push(Token {
                token: TokenType::End("".to_string()),
                space_before,
                line,
                col,
            });
        }

        Ok(&self.output)
    }
}

impl Tokenizer {
    pub fn handle_name(&mut self) -> Result<(), AsError> {
        let line = self.line;
        let col = self.col;
        let space_before = self.space_before;

        let name_start = self.index;

        if matches!(self.peek(0), Some('.')) && matches!(self.peek(1), Some(' ' | '\t')) {
            self.advance(1);
        } else {
            if matches!(self.peek(0), Some('.')) {
                self.advance(1);
            }

            if matches!(self.peek(0), Some('A'..='Z' | 'a'..='z' | '_')) {
                while matches!(
                    self.peek(0),
                    Some('A'..='Z' | 'a'..='z' | '_' | '.' | '0'..='9' | '$')
                ) {
                    self.advance(1);
                }
            } else {
                return Err(AsError {
                    error_type: ErrorType::None,
                    location: ErrorLocation::Tokenizer,
                    line,
                    col,
                    message: "잘못된 name head".to_string(),
                });
            }
        }

        let name_string = self.origianl[name_start..self.index]
            .iter()
            .collect::<String>();

        self.output.push(Token {
            token: TokenType::Name(name_string),
            space_before,
            line,
            col,
        });

        if space_before {
            self.space_before = false;
        }

        Ok(())
    }

    pub fn handle_punct(&mut self) -> Result<(), AsError> {
        let line = self.line;
        let col = self.col;
        let space_before = self.space_before;

        if matches!(
            self.peek(0),
            Some(':' | ',' | '(' | ')' | '%' | '$' | '@' | '+' | '-' | '*' | '/' | '~' | '^')
        ) {
            self.output.push(Token {
                token: TokenType::Punct(
                    self.peek(0)
                        .unwrap()
                        .to_string(),
                ),
                space_before,
                line,
                col,
            });
            self.advance(1);
            Ok(())
        } else {
            if matches!(self.peek(1), Some('<' | '>' | '&' | '|' | '=')) {
                let punct: String = self
                    .peek(0)
                    .unwrap()
                    .to_string()
                    + &self
                        .peek(1)
                        .unwrap()
                        .to_string();

                if matches!(
                    &punct[..],
                    "<<" | ">>" | "&&" | "||" | "<=" | ">=" | "==" | "!=" | "<>"
                ) {
                    self.output.push(Token {
                        token: TokenType::Punct(punct),
                        space_before,
                        line,
                        col,
                    });
                    self.advance(2);
                    Ok(())
                } else {
                    Err(AsError {
                        error_type: ErrorType::None,
                        location: ErrorLocation::Tokenizer,
                        line,
                        col,
                        message: "잘못된 punct".to_string(),
                    })
                }
            } else {
                Err(AsError {
                    error_type: ErrorType::None,
                    location: ErrorLocation::Tokenizer,
                    line,
                    col,
                    message: "잘못된 punct".to_string(),
                })
            }
        }
    }

    pub fn handle_comment(&mut self) -> Result<(), AsError> {
        let line = self.line;
        let col = self.col;
        let space_before = self.space_before;

        let comment_start = self.index;

        // 거부할 #
        if self.line_state == LineState::LineHead {
            self.advance(1);

            self.jump_whitespace();

            if matches!(self.peek(0), Some('0'..='9')) {
                while matches!(self.peek(0), Some('0'..='9')) {
                    self.advance(1);
                }
                if matches!(self.peek(0), Some('"')) {
                    return Err(AsError {
                        error_type: ErrorType::NotImplemented,
                        location: ErrorLocation::Tokenizer,
                        line,
                        col,
                        message: "위치 표시는 허용되지 않습니다.".to_string(),
                    });
                }
            } else if matches!(self.peek(0), Some('A'..='Z' | 'a'..='z' | '_')) {
                let directive_start = self.index;
                while matches!(self.peek(0), Some('A'..='Z' | 'a'..='z' | '0'..='9' | '_')) {
                    self.advance(1);
                }

                let directive = self.origianl[directive_start..self.index]
                    .iter()
                    .collect::<String>();
                if matches!(
                    &directive[..],
                    "if" | "ifdef"
                        | "ifndef"
                        | "elif"
                        | "elifndef"
                        | "else"
                        | "endif"
                        | "define"
                        | "undef"
                        | "include"
                        | "include_next"
                        | "error"
                        | "warning"
                        | "pragma"
                        | "line"
                        | "embed"
                        | "import"
                ) {
                    return Err(AsError {
                        error_type: ErrorType::NotImplemented,
                        location: ErrorLocation::Tokenizer,
                        line,
                        col,
                        message: "전처리 안 된 파일".to_string(),
                    });
                }
            }
        }

        while !(matches!(self.peek(0), Some('\n')) || self.start_with("\r\n")) {
            self.advance(1);
        }

        let comment = self.origianl[comment_start..self.index]
            .iter()
            .collect::<String>();

        self.output.push(Token {
            token: TokenType::Comment(comment),
            space_before,
            line,
            col,
        });

        Ok(())
    }

    pub fn handle_end(&mut self) -> Result<(), AsError> {
        let line = self.line;
        let col = self.col;
        let space_before = self.space_before;

        if matches!(self.peek(0), Some('\r')) && !self.start_with("\r\n") {
            return Err(AsError {
                error_type: ErrorType::None,
                location: ErrorLocation::Tokenizer,
                line,
                col,
                message: "\\r만으로는 줄을 끝낼 수 없음".to_string(),
            });
        }

        self.output.push(Token {
            token: TokenType::End(
                self.peek(0)
                    .unwrap()
                    .to_string(),
            ),
            space_before,
            line,
            col,
        });

        if matches!(self.peek(0), Some('\n')) || self.start_with("\r\n") {
            self.line += 1;
        }

        self.advance(1);

        if matches!(self.peek(0), Some('\n')) || self.start_with("\r\n") {
            self.col = 1;
        }

        Ok(())
    }

    pub fn handle_number(&mut self) -> Result<(), AsError> {
        let line = self.line;
        let col = self.col;
        let space_before = self.space_before;

        let number_start = self.index;

        while matches!(
            self.peek(0),
            Some('0'..='9' | 'A'..='Z' | 'a'..='z' | '_' | '.' | '$')
        ) {
            self.advance(1);
        }

        let number = self.origianl[number_start..self.index]
            .iter()
            .collect::<String>();

        if number.contains(|char| matches!(char, '.' | '_' | '$' | 'G'..='Z' | 'g'..='z')) {
            Err(AsError {
                error_type: ErrorType::NotImplemented,
                location: ErrorLocation::Tokenizer,
                line,
                col,
                message: "숫자에 . _ $ G-Z g-z 이 포함됨".to_string(),
            })
        } else {
            if number.starts_with("0x") | number.starts_with("0X") {
                // 16진수
                match u64::from_str_radix(
                    number
                        .trim_prefix("0x")
                        .trim_prefix("0X"),
                    16,
                ) {
                    Ok(_) => {
                        self.output.push(Token {
                            token: TokenType::Number(number),
                            space_before,
                            line,
                            col,
                        });
                        Ok(())
                    }
                    Err(_) => Err(AsError {
                        error_type: ErrorType::None,
                        location: ErrorLocation::Tokenizer,
                        line,
                        col,
                        message: "잘못된 16진수".to_string(),
                    }),
                }
            } else if number == "0" {
                // 0
                self.output.push(Token {
                    token: TokenType::Number(number),
                    space_before,
                    line,
                    col,
                });
                Ok(())
            } else if number.starts_with("0") && number.len() != 1 {
                // 8진수 에러
                Err(AsError {
                    error_type: ErrorType::NotImplemented,
                    location: ErrorLocation::Tokenizer,
                    line,
                    col,
                    message: "8진수는 허용되지 않음".to_string(),
                })
            } else {
                if number.ends_with("b") | number.ends_with("f") {
                    match u64::from_str_radix(
                        number
                            .trim_suffix("b")
                            .trim_suffix("f"),
                        10,
                    ) {
                        Ok(_) => {
                            self.output.push(Token {
                                token: TokenType::Number(number),
                                space_before,
                                line,
                                col,
                            });
                            Ok(())
                        }
                        Err(_) => Err(AsError {
                            error_type: ErrorType::None,
                            location: ErrorLocation::Tokenizer,
                            line,
                            col,
                            message: "잘못된 10진수".to_string(),
                        }),
                    }
                } else {
                    match u64::from_str_radix(&number, 10) {
                        Ok(_) => {
                            self.output.push(Token {
                                token: TokenType::Number(number),
                                space_before,
                                line,
                                col,
                            });
                            Ok(())
                        }
                        Err(_) => Err(AsError {
                            error_type: ErrorType::None,
                            location: ErrorLocation::Tokenizer,
                            line,
                            col,
                            message: "잘못된 10진수".to_string(),
                        }),
                    }
                }
            }
        }
    }
}

impl Tokenizer {
    pub fn peek(&self, displacement: isize) -> Option<char> {
        self.origianl
            .get(
                self.index
                    .saturating_add_signed(displacement),
            )
            .copied()
    }

    pub fn advance(&mut self, displacement: isize) {
        self.index = self
            .index
            .saturating_add_signed(displacement);
        self.col = self
            .col
            .saturating_add_signed(displacement);
    }

    pub fn start_with(&self, str: &str) -> bool {
        match self
            .origianl
            .get(self.index..)
        {
            Some(slice) => slice.starts_with(
                &str.chars()
                    .collect::<Vec<char>>()[..],
            ),
            None => false,
        }
    }

    pub fn jump_whitespace(&mut self) -> usize {
        let mut count = 0;
        while matches!(self.peek(0), Some(' ' | '\t')) {
            self.advance(1);
            count += 1;
        }
        count
    }
}
