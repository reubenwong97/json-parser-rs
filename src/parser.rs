use std::fmt::Display;

use crate::tokens::Token;

#[derive(Debug)]
pub enum Json {
    Object { key: String, value: Box<Json> },
    Array { members: Vec<Json> },
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
}

#[derive(Debug)]
pub enum Error {
    SyntaxError,
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

pub fn parse(tokens: &[Token]) -> Result<Json> {
    let mut iter = tokens.iter().peekable();

    todo!()
}
