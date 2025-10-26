use std::fmt::Display;

use crate::tokens::Token;

/// [Spec](https://datatracker.ietf.org/doc/html/rfc7159#section-3) on values
#[derive(Debug, PartialEq)]
pub enum Json {
    Object { key: String, value: Box<Json> },
    Array(Vec<Json>),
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
    let mut array: Vec<Json> = Vec::new();
    // Consume the '['
    tokens.next();
    // `tokens.peek()` will now refer to the next value, which is what `parse_value` will use
    let value = parse_value(tokens)?;
    array.push(value);
    println!("Next token: {:?}", tokens.peek());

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
    let key_string = string(tokens)?;

    match tokens.next() {
        Some(Token::Colon) => {}
        _ => return Err(Error::UnexpectedValue),
    }

    let object = Json::Object {
        // Unpack the Json::String that I expect. If its somehow something else, return out an
        // error. I love that I can pattern match and return an expression into a variable.
        key: if let Json::String(string) = key_string {
            string
        } else {
            return Err(Error::UnexpectedValue);
        },
        value: Box::new(parse_value(tokens)?),
    };
    // Consume the '}'
    tokens.next();
    Ok(object)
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
        assert_eq!(
            result.unwrap(),
            Json::Object {
                key: String::from("name"),
                value: Box::new(Json::String(String::from("john")))
            }
        );
        Ok(())
    }
}
