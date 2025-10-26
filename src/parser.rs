use std::collections::HashMap;
use std::fmt::Display;

use crate::tokens::Token;

/// [Spec](https://datatracker.ietf.org/doc/html/rfc7159#section-3) on values
#[derive(Debug, PartialEq)]
pub enum Json {
    Object(HashMap<String, Json>),
    Array(Vec<Json>),
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
}

#[derive(Debug)]
pub enum Error {
    ExpectedColon,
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
    let mut array: Vec<Json> = Vec::new();
    // Consume the '['
    tokens.next();
    // `tokens.peek()` will now refer to the next value, which is what `parse_value` will use
    let value = parse_value(tokens)?;
    array.push(value);

    loop {
        match tokens.peek() {
            Some(Token::Comma) => {
                tokens.next();
            }
            Some(Token::RightBracket) => break,
            _ => array.push(parse_value(tokens)?),
        }
    }
    // Consume the ']'
    tokens.next();
    Ok(Json::Array(array))
}

fn object<'a, I>(tokens: &mut std::iter::Peekable<I>) -> Result<Json>
where
    I: Iterator<Item = &'a Token>,
{
    // Consume the '{'
    tokens.next();
    // NOTE: This let-else pattern is nice to learn, but I realised I have a function just for
    // parsing strings that builds in this expectation.
    // let Json::String(key_string) = parse_value(tokens)? else {
    //     return Err(Error::UnexpectedValue);
    // };
    let mut object = HashMap::new();

    loop {
        // NOTE: Use case for a let-else, is basically to check something matches some structure,
        // but we don't do anything if it matches the structure, and are only really interested in
        // the else branch. Of course, it can hold on to variables if its part of the pattern.
        let Json::String(key) = string(tokens)? else {
            return Err(Error::UnexpectedValue);
        };
        let Some(Token::Colon) = tokens.next() else {
            return Err(Error::ExpectedColon);
        };
        let value = parse_value(tokens)?;
        object.insert(key, value);

        match tokens.next() {
            Some(Token::Comma) => {}
            Some(Token::RightBrace) => break,
            _ => return Err(Error::UnexpectedValue),
        }
    }
    Ok(Json::Object(object))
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
    use std::collections::HashMap;

    use crate::parser::{Error, Json, Result, parse};
    use crate::tokens::tokenize;

    #[test]
    fn test_parse_number() -> Result<()> {
        let tokens = tokenize("5.0".into()).map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Json::Number(5.0));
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

    #[test]
    fn test_parse_array() -> Result<()> {
        let tokens = tokenize("[1, 2, \"hello\"]".into()).map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        assert!(result.is_ok());
        Ok(())
    }

    #[test]
    fn test_parse_simple_object() -> Result<()> {
        let tokens = tokenize("{ \"name\": \"john\" } ".into()).map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        assert!(result.is_ok());
        let mut map = HashMap::new();
        map.insert("name".into(), Json::String("john".into()));
        assert_eq!(result.unwrap(), Json::Object(map));
        Ok(())
    }

    #[test]
    fn test_general_parse() -> Result<()> {
        let tokens =
            tokenize("{ \"weight\": {\"name\": \"john\", \"weights\": [1, 2, 3]}} ".into())
                .map_err(|_| Error::SyntaxError)?;
        let result = parse(&tokens);
        let mut inner_map = HashMap::new();
        inner_map.insert("name".into(), Json::String("john".into()));
        inner_map.insert(
            "weights".into(),
            Json::Array(vec![
                Json::Number(1.0),
                Json::Number(2.0),
                Json::Number(3.0),
            ]),
        );
        let mut map = HashMap::new();
        map.insert("weight".into(), Json::Object(inner_map));
        assert_eq!(result.unwrap(), Json::Object(map));
        Ok(())
    }
}
