mod token;

use token::*;

#[derive(Debug, PartialEq)]
pub struct Tokenizer {
    origianl: Vec<char>,

    index: usize,

    line: usize,
    col: usize,
}

impl Tokenizer {
}
