pub mod error;
pub mod parser;
pub mod tokenizer;

use std::sync::OnceLock;
use std::{fs, io};

use crate::parser::*;
use crate::tokenizer::*;

static SOURCE_TEXT: OnceLock<String> = OnceLock::new();

fn init_source(path: &str) {
    let content = fs::read_to_string(path).expect("jcc-as: cannot read file");

    SOURCE_TEXT
        .set(content)
        .unwrap();
}

fn get_source() -> &'static str {
    SOURCE_TEXT.get().unwrap()
}

fn main() -> io::Result<()> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| {
            dir.join("in.text")
                .to_string_lossy()
                .into_owned()
        });
    init_source(&path);

    let mut tokenizer = Tokenizer::from(get_source().to_string());

    let tokens = tokenizer.tokenize().unwrap();

    println!("{:#?}", tokens);

    let parser = Parser::from(tokens);

    let statments = parser.parse().unwrap();

    println!("{:#?}", statments);

    Ok(())
}
