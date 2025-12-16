use std::fmt;

#[derive(Debug, Clone)]
pub enum ParseError {
    UnexpectedToken { expected: String, found: String, pos: usize },
    UnexpectedChar { ch: char, pos: usize },
    UnexpectedEof,
    InvalidNumber { text: String, pos: usize },
    InvalidString { pos: usize },
    Custom(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedToken { expected, found, pos } => {
                write!(f, "Unexpected token at position {}: expected '{}', found '{}'", pos, expected, found)
            }
            ParseError::UnexpectedChar { ch, pos } => {
                write!(f, "Unexpected character '{}' at position {}", ch, pos)
            }
            ParseError::UnexpectedEof => {
                write!(f, "Unexpected end of input")
            }
            ParseError::InvalidNumber { text, pos } => {
                write!(f, "Invalid number '{}' at position {}", text, pos)
            }
            ParseError::InvalidString { pos } => {
                write!(f, "Invalid string literal at position {}", pos)
            }
            ParseError::Custom(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone)]
pub enum TranslateError {
    ParseError(ParseError),
    UnsupportedFeature(String),
    Custom(String),
}

impl fmt::Display for TranslateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TranslateError::ParseError(e) => write!(f, "Parse error: {}", e),
            TranslateError::UnsupportedFeature(feature) => {
                write!(f, "Unsupported feature: {}", feature)
            }
            TranslateError::Custom(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for TranslateError {}

impl From<ParseError> for TranslateError {
    fn from(err: ParseError) -> Self {
        TranslateError::ParseError(err)
    }
}

pub type Result<T> = std::result::Result<T, ParseError>;
pub type TranslateResult<T> = std::result::Result<T, TranslateError>;
