#[derive(Debug, PartialEq)]
pub struct AsError {
    pub error_type: ErrorType,
    pub location: ErrorLocation,
    pub line: usize,
    pub col: usize,
    pub message: String,
}

#[derive(Debug, PartialEq)]
pub enum ErrorType {
    None,
    NotImplemented,
}

#[derive(Debug, PartialEq)]
pub enum ErrorLocation {
    Tokenizer,
    Parser,
}
