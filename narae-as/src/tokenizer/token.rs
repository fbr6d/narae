#[derive(Debug, PartialEq, Clone)]
pub struct Token {
    pub token: TokenType,

    pub space_before: bool,
    pub line: usize,
    pub col: usize,

    pub index: usize,
    pub len: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub enum TokenType {
    Name(String),
    Punct(String),
    Number(String),
    String(String),
    Comment(String),
    End(String),
}
