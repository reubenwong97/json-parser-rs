//! Functionality for tokenizing an input string into JSON tokens.
//!
//! Information on the JSON spec is obtained from this [RFC](https://datatracker.ietf.org/doc/html/rfc7159).
//!
//! This [blog post](https://petermalmgren.com/token-scanning-with-rust/) is really useful in going
//! through the process of lexing without being specific to lexing JSON strings.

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

pub fn tokenize(input: String) -> Vec<Token> {
    let mut char_indices = input.char_indices().peekable();
    let mut tokens: Vec<Token> = Vec::new();

    while let Some((pos, ch)) = char_indices.next() {
        let token = match ch {
            '{' => Token::LeftBrace,
            '}' => Token::RightBrace,
            '[' => Token::LeftBracket,
            ']' => Token::RightBracket,
            ',' => Token::Comma,
            ':' => Token::Colon,
            _ => todo!(),
        };
        tokens.push(token);
    }

    tokens
}

#[cfg(test)]
mod tests {
    use crate::tokens::{Token, tokenize};

    #[test]
    fn test_simple_tokenize() {
        assert_eq!(
            tokenize("{ }".into()),
            vec![Token::LeftBrace, Token::RightBrace]
        );
    }
}
