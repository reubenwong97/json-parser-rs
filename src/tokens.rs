//! Functionality for tokenizing an input string into JSON tokens.
//!
//! Information on the JSON spec is obtained from this [RFC](https://datatracker.ietf.org/doc/html/rfc7159).
//!
//! This [blog post](https://petermalmgren.com/token-scanning-with-rust/) is really useful in going
//! through the process of lexing without being specific to lexing JSON strings.

use derive_more::From;
use std::{iter::Peekable, str::CharIndices};

/// Enumeration of supported tokens in JSON.
///
/// # Token Types
///
/// Lifted from the afore-mentioned RFC, JSON grammar includes:
/// - 6 structural characters
/// - strings
/// - numbers
/// - 3 literal names
///
/// These then make a corresponding appearance as the various token types described by the `Token`
/// struct.
#[derive(Debug, PartialEq)]
pub enum Token {
    // -- These are the 6 structural characters --
    /// The '{' character
    /// begin-object    = ws %x7B ws  ; { left curly bracket
    LeftBrace,
    /// The '}' character
    /// end-object      = ws %x7D ws  ; } right curly bracket
    RightBrace,
    /// The '[' character
    /// begin-array     = ws %x5B ws  ; [ left square bracket
    LeftBracket,
    /// The ']' character
    /// end-array       = ws %x5D ws  ; ] right square bracket
    RightBracket,
    /// The ',' character
    /// value-separator = ws %x2C ws  ; , comma
    Comma,
    /// The ':' character
    /// name-separator  = ws %x3A ws  ; : colon
    Colon,
    // -- These are the 3 literal names --
    /// `null`
    Null,
    /// `false`
    False,
    /// `true`
    True,
    // These are for strings and numbers
    /// Number literal
    Number(f64),
    /// String literals
    String(String),
}

#[derive(Debug, From)]
pub enum Error {
    InvalidCharacter(char),
    UnterminatedString,
    IncompleteInput,
    #[from]
    NumberParseFailure(std::num::ParseFloatError),
}

pub type Result<T> = std::result::Result<T, Error>;

impl core::fmt::Display for Error {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(fmt, "{self:?}")
    }
}

impl std::error::Error for Error {}

fn match_literal(char_indices: &mut Peekable<CharIndices>, expected: &[char]) -> Result<()> {
    for expected_char in expected {
        match char_indices.peek() {
            Some((_, ch)) if ch == expected_char => {
                char_indices.next();
            }
            Some((_, ch)) => return Err(Error::InvalidCharacter(*ch)),
            None => return Err(Error::IncompleteInput),
        }
    }
    Ok(())
}

pub fn tokenize(input: String) -> Result<Vec<Token>> {
    let mut char_indices = input.char_indices().peekable();
    let mut tokens: Vec<Token> = Vec::new();

    while let Some((pos, ch)) = char_indices.next() {
        match ch {
            '{' => tokens.push(Token::LeftBrace),
            '}' => tokens.push(Token::RightBrace),
            '[' => tokens.push(Token::LeftBracket),
            ']' => tokens.push(Token::RightBracket),
            ',' => tokens.push(Token::Comma),
            ':' => tokens.push(Token::Colon),
            '"' => {
                // NOTE: The first '"' is already consumed
                let mut last_matched: char = '\0';
                let s: String = char_indices
                    .by_ref()
                    // Documentation on [take_while](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take_while)
                    // `take_while` returns a `TakeWhile` iterator, and doesn't actually do any
                    // taking. You need to advance it calling `next()`, or in our case
                    // `collect()`-ing the iterator. It will yield elements while the predicate is
                    // `true`, and no longer yield upon the first `false`, which is the ending '"'
                    // in our case. Note that the ending '"' is not yielded BUT it is consumed
                    // because `take_while` will need to see that element. It was consumed to see
                    // if iteration should stop, and will not yield that value, but is not placed
                    // back into the iterator.
                    //
                    // Therefore, since both ends of the '"' are not collected, we just nice have
                    // the actual contents of the string inside `s`.
                    .take_while(|(_pos, c)| {
                        last_matched = *c;
                        *c != '"'
                    })
                    .map(|(_pos, c)| c)
                    .collect();

                // At this point, if we have stopped, its because we ran out of tokens, or we hit a
                // '"'. We just need to check which case that is.

                match last_matched {
                    '"' => tokens.push(Token::String(s)),
                    _ => return Err(Error::UnterminatedString),
                }
            }
            'n' => {
                match_literal(&mut char_indices, &['u', 'l', 'l'])?;
                tokens.push(Token::Null);
            }
            't' => {
                match_literal(&mut char_indices, &['r', 'u', 'e'])?;
                tokens.push(Token::True);
            }
            'f' => {
                match_literal(&mut char_indices, &['a', 'l', 's', 'e'])?;
                tokens.push(Token::False);
            }
            c if c.is_numeric() => {
                let mut number = String::from(ch);
                let mut has_decimal = false;
                while let Some((_, ch)) = char_indices.peek() {
                    match ch {
                        ch if ch.is_numeric() => number.push(*ch),
                        ch if *ch == '.' && !has_decimal => {
                            number.push(*ch);
                            has_decimal = true;
                        }
                        _ => break,
                    }
                    char_indices.next();
                }
                tokens.push(Token::Number(number.parse::<f64>()?));
            }
            // Not collecting the token into a variable is more flexible, because it allows us to
            // have branches that don't do anything. If we always have to return something, then
            // this block becomes harder to write.
            c if c.is_whitespace() => {}
            // This char is a catchall, and all unrecognized symbols will be errors
            c => return Err(Error::InvalidCharacter(c)),
        }
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use crate::tokens::Result;
    use crate::tokens::{Token, tokenize};

    #[test]
    fn test_simple_tokenize() -> Result<()> {
        assert_eq!(
            tokenize("{ }".into())?,
            vec![Token::LeftBrace, Token::RightBrace]
        );
        Ok(())
    }

    #[test]
    fn test_simple_string() -> Result<()> {
        assert_eq!(
            tokenize("\"hello!\"".into())?,
            vec![Token::String("hello!".into())]
        );
        Ok(())
    }

    #[test]
    fn test_null_literal() -> Result<()> {
        assert_eq!(tokenize("null".into())?, vec![Token::Null]);
        Ok(())
    }

    #[test]
    fn test_general_lex() -> Result<()> {
        assert_eq!(
            tokenize("{ \"hello\" \t\n   :   [\"this\n\", \"is\"]   }  ".into())?,
            vec![
                Token::LeftBrace,
                Token::String("hello".into()),
                Token::Colon,
                Token::LeftBracket,
                Token::String("this\n".into()),
                Token::Comma,
                Token::String("is".into()),
                Token::RightBracket,
                Token::RightBrace,
            ]
        );
        Ok(())
    }

    #[test]
    fn test_array_lex() -> Result<()> {
        assert_eq!(
            tokenize("[1, 2, \"hello\"]".into())?,
            vec![
                Token::LeftBracket,
                Token::Number(1.0),
                Token::Comma,
                Token::Number(2.0),
                Token::Comma,
                Token::String(String::from("hello")),
                Token::RightBracket,
            ]
        );
        Ok(())
    }

    #[test]
    fn test_numerical_parse() -> Result<()> {
        assert_eq!(
            tokenize("{ \"x\": 5.0 } ".into())?,
            vec![
                Token::LeftBrace,
                Token::String("x".into()),
                Token::Colon,
                Token::Number(5.0),
                Token::RightBrace
            ]
        );
        Ok(())
    }

    #[test]
    fn test_incomplete_literal() {
        let result = tokenize("nul".into());
        assert!(result.is_err());
        assert!(matches!(result, Err(crate::tokens::Error::IncompleteInput)));
    }

    #[test]
    fn test_unrecognized_ch_error() {
        let result = tokenize("😍".into());
        assert!(result.is_err());
        // NOTE: learnt a good way of matching errors in tests!
        assert!(matches!(result, Err(crate::tokens::Error::InvalidCharacter(ch)) if ch == '😍'));
    }

    #[test]
    fn test_unterminated() {
        let result = tokenize("\"Unterminated string".into());
        assert!(result.is_err());
        assert!(matches!(
            result,
            Err(crate::tokens::Error::UnterminatedString)
        ));
    }
}
