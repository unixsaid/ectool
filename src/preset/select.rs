use std::{iter::Peekable, str::Chars};

use serde::{Deserialize, Deserializer};
use serde_json::Value as Json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SelectError {
    #[error("invalid character {0}")]
    InvalidCharacter(char),
    #[error("expected identifier")]
    ExpectedIdentifier,
    #[error("expected closing bracket")]
    ExpectedClosingBracket,
    #[error("identifier cannot start with a digit: {0}")]
    DigitLeadingIdentifier(String),
    #[error("empty bracket")]
    EmptyBracket,
    #[error("unterminated quote")]
    UnterminatedQuote,
    #[error("unterminated escape")]
    UnterminatedEscape,
    #[error("unterminated '['")]
    UnterminatedBracket,
}

#[derive(Debug, Clone)]
pub enum Select {
    Key(String),
    Index(usize),
}

impl Select {
    pub fn parse(s: &str) -> Result<Vec<Self>, SelectError> {
        let mut out: Vec<Self> = Vec::new();

        let mut chars = s.chars().peekable();

        if chars.peek().is_some() {
            out.push(Self::parse_ident(&mut chars)?);
        }

        while let Some(c) = chars.next() {
            match c {
                '.' => {
                    out.push(Self::parse_ident(&mut chars)?);
                }

                '[' => {
                    out.push(Self::parse_bracket(&mut chars)?);
                }

                _ => return Err(SelectError::InvalidCharacter(c)),
            }
        }

        Ok(out)
    }

    fn parse_ident(chars: &mut Peekable<Chars>) -> Result<Self, SelectError> {
        let mut identifier = String::new();

        while let Some(next) = chars.next_if(|&n| Self::is_ident(n)) {
            identifier.push(next);
        }

        if identifier.is_empty() {
            return Err(SelectError::ExpectedIdentifier);
        }

        if identifier.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(SelectError::DigitLeadingIdentifier(identifier));
        }

        Ok(Select::Key(identifier))
    }

    fn parse_bracket(chars: &mut Peekable<Chars>) -> Result<Self, SelectError> {
        let sel: Select = match chars.next() {
            Some(q @ ('"' | '\'')) => {
                let mut key = String::new();

                loop {
                    match chars.next() {
                        Some(c) if c == q => break,
                        Some('\\') => match chars.next() {
                            Some(e) => key.push(e),
                            None => return Err(SelectError::UnterminatedEscape),
                        },
                        Some(c) => key.push(c),
                        None => return Err(SelectError::UnterminatedQuote),
                    }
                }

                Select::Key(key)
            }
            Some(d) if d.is_ascii_digit() => {
                let mut index = String::from(d);

                while let Some(d) = chars.next_if(|d| d.is_ascii_digit()) {
                    index.push(d);
                }

                Select::Index(index.parse::<usize>().expect("failed to parse index"))
            }
            Some(']') => return Err(SelectError::EmptyBracket),
            Some(c) => return Err(SelectError::InvalidCharacter(c)),
            None => return Err(SelectError::UnterminatedBracket),
        };

        match chars.next() {
            Some(']') => Ok(sel),
            Some(_) => Err(SelectError::ExpectedClosingBracket),
            None => Err(SelectError::UnterminatedBracket),
        }
    }

    fn is_ident(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
}

pub fn deserialize_select<'de, D>(d: D) -> Result<Vec<Select>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(d)?;

    Select::parse(&s).map_err(serde::de::Error::custom)
}

#[derive(Debug, Error)]
pub enum ResolveError {
    #[error("key {0} not found")]
    KeyNotFound(String),
    #[error("index {0} out of bounds")]
    IndexOutOfBounds(usize),
    #[error("cannot use key '{key}' on {found}")]
    NotAnObject { key: String, found: &'static str },
    #[error("cannot use index {index} on {found}")]
    NotAnArray { index: usize, found: &'static str },
}

fn type_name(v: &Json) -> &'static str {
    match v {
        Json::Null => "null",
        Json::Bool(_) => "a boolean",
        Json::Number(_) => "a number",
        Json::String(_) => "a string",
        Json::Array(_) => "an array",
        Json::Object(_) => "an object",
    }
}

pub fn get<'a>(root: &'a Json, selector: &'a [Select]) -> Result<&'a Json, ResolveError> {
    let mut cur = root;

    for s in selector {
        cur = match (s, cur) {
            (Select::Key(k), Json::Object(obj)) => obj
                .get(k)
                .ok_or_else(|| ResolveError::KeyNotFound(k.clone()))?,
            (Select::Index(i), Json::Array(arr)) => {
                arr.get(*i).ok_or(ResolveError::IndexOutOfBounds(*i))?
            }
            (Select::Key(k), other) => {
                return Err(ResolveError::NotAnObject {
                    key: k.clone(),
                    found: type_name(other),
                });
            }
            (Select::Index(i), other) => {
                return Err(ResolveError::NotAnArray {
                    index: *i,
                    found: type_name(other),
                });
            }
        }
    }

    Ok(cur)
}

pub fn get_mut<'a>(
    root: &'a mut Json,
    selector: &'a [Select],
) -> Result<&'a mut Json, ResolveError> {
    let mut cur = root;

    for s in selector {
        cur = match (s, cur) {
            (Select::Key(k), Json::Object(obj)) => obj
                .get_mut(k)
                .ok_or_else(|| ResolveError::KeyNotFound(k.clone()))?,
            (Select::Index(i), Json::Array(arr)) => {
                arr.get_mut(*i).ok_or(ResolveError::IndexOutOfBounds(*i))?
            }
            (Select::Key(k), other) => {
                return Err(ResolveError::NotAnObject {
                    key: k.clone(),
                    found: type_name(other),
                });
            }
            (Select::Index(i), other) => {
                return Err(ResolveError::NotAnArray {
                    index: *i,
                    found: type_name(other),
                });
            }
        }
    }

    Ok(cur)
}
