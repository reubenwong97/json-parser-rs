use std::fmt::Display;

use derive_more::From;

pub mod parser;
pub mod tokens;

pub use parser::parse;
pub use tokens::tokenize;

#[derive(Debug, From)]
pub enum Error {
    #[from]
    ParserError(parser::Error),
    #[from]
    TokenizeError(tokens::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
