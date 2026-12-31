#[derive(Debug, PartialEq)]
pub struct Token {
    pub token: TokenType,

    pub space_before: bool,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, PartialEq)]
pub enum TokenType {
    None,
    Name(String),
    Punct(String),
    Number(String),
    String(String),
    CharConst(String),
    Comment(String),
    End(String),
}
