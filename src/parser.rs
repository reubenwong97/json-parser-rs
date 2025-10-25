use std::fmt::Display;

use crate::tokens::Token;

/// [Spec](https://datatracker.ietf.org/doc/html/rfc7159#section-3) on values
#[derive(Debug, PartialEq)]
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
    UnexpectedValue,
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

fn number<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    if let Some(Token::Number(number)) = tokens.peek() {
        tokens.next();
        Ok(Json::Number(*number))
    } else {
        Err(Error::SyntaxError)
    }
}

fn null<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    if let Some(Token::Null) = tokens.peek() {
        tokens.next();
        Ok(Json::Null)
    } else {
        Err(Error::SyntaxError)
    }
}

fn boolean<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    match tokens.peek() {
        Some(Token::True) => {
            tokens.next();
            Ok(Json::Boolean(true))
        }
        Some(Token::False) => {
            tokens.next();
            Ok(Json::Boolean(false))
        }
        _ => Err(Error::SyntaxError),
    }
}

fn string<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    if let Some(Token::String(str)) = tokens.peek() {
        tokens.next();
        Ok(Json::String(str.clone()))
    } else {
        Err(Error::SyntaxError)
    }
}

fn array<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    todo!()
}

fn object<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    todo!()
}

fn parse_value<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    match tokens.peek() {
        Some(Token::Number(_)) => number(tokens),
        Some(Token::Null) => null(tokens),
        Some(Token::False | Token::True) => boolean(tokens),
        Some(Token::String(_)) => string(tokens),
        Some(Token::LeftBracket) => array(tokens),
        Some(Token::LeftBrace) => object(tokens),
        _ => Err(Error::UnexpectedValue),
    }
}

pub fn parse(tokens: &[Token]) -> Result<Json> {
    let mut iter = tokens.iter().peekable();

    parse_value(&mut iter)
}

#[cfg(test)]
mod tests {
    use crate::parser::{Error, Json, Result, parse};
    use crate::tokens::tokenize;

    #[test]
    fn test_parse_number() -> Result<()> {
        let tokens = tokenize("5".into()).map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        assert!(result.is_ok());
        assert!(matches!(result, Ok(Json::Number(5.0))));
        Ok(())
    }

    #[test]
    fn test_parse_null() -> Result<()> {
        let tokens = tokenize("null".into()).map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        assert!(result.is_ok());
        assert!(matches!(result, Ok(Json::Null)));
        Ok(())
    }

    #[test]
    fn test_parse_bool() -> Result<()> {
        let tokens = tokenize("true".into()).map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        assert!(result.is_ok());
        assert!(matches!(result, Ok(Json::Boolean(true))));
        Ok(())
    }

    #[test]
    fn test_parse_string() -> Result<()> {
        let tokens = tokenize("\"hello\"".into()).map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Json::String(String::from("hello")));
        Ok(())
    }
}
