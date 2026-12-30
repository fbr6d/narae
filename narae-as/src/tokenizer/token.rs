#[derive(Debug, PartialEq)]
pub struct Token {
    token: TokenType,

    space_before: bool,
    line: usize,
    col: usize,
}

#[derive(Debug, PartialEq)]
pub enum TokenType {
    Name(String),
    Punct(String),
    Number(String),
    String(String),
    CharConst(String),
    Comment(String),
    End(String),
}
