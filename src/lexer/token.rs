//! SQL tokens
//!
//! Based on Alibaba Druid's Token design

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    // Keywords - Basic
    Select,
    Insert,
    Update,
    Delete,
    From,
    Where,
    Join,
    Left,
    Right,
    Inner,
    Outer,
    On,
    As,
    
    // Keywords - Logical
    And,
    Or,
    Not,
    In,
    Exists,
    Between,
    Like,
    Is,
    Null,
    
    // Keywords - Clauses
    Group,
    Having,
    Order,
    By,
    Limit,
    Offset,
    
    // Keywords - DDL
    Create,
    Alter,
    Drop,
    Table,
    Index,
    View,
    
    // Keywords - Functions
    Distinct,
    All,
    
    // Literals
    Identifier,
    Number,
    String,
    
    // Operators
    Eq,          // =
    Ne,          // != or <>
    Lt,          // <
    Gt,          // >
    Le,          // <=
    Ge,          // >=
    Plus,        // +
    Minus,       // -
    Star,        // *
    Slash,       // /
    Percent,     // %
    Concat,      // ||
    
    // Punctuation
    LParen,      // (
    RParen,      // )
    Comma,       // ,
    Semicolon,   // ;
    Dot,         // .
    
    // Special
    Eof,
}

impl Token {
    /// Check if this token is a keyword
    pub fn is_keyword(&self) -> bool {
        matches!(
            self,
            Token::Select
                | Token::Insert
                | Token::Update
                | Token::Delete
                | Token::From
                | Token::Where
                | Token::Join
                | Token::And
                | Token::Or
                | Token::Not
        )
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Token::Select => "SELECT",
            Token::Insert => "INSERT",
            Token::Update => "UPDATE",
            Token::Delete => "DELETE",
            Token::From => "FROM",
            Token::Where => "WHERE",
            Token::Join => "JOIN",
            Token::Left => "LEFT",
            Token::Right => "RIGHT",
            Token::Inner => "INNER",
            Token::Outer => "OUTER",
            Token::On => "ON",
            Token::As => "AS",
            Token::And => "AND",
            Token::Or => "OR",
            Token::Not => "NOT",
            Token::In => "IN",
            Token::Exists => "EXISTS",
            Token::Between => "BETWEEN",
            Token::Like => "LIKE",
            Token::Is => "IS",
            Token::Null => "NULL",
            Token::Group => "GROUP",
            Token::Having => "HAVING",
            Token::Order => "ORDER",
            Token::By => "BY",
            Token::Limit => "LIMIT",
            Token::Offset => "OFFSET",
            Token::Create => "CREATE",
            Token::Alter => "ALTER",
            Token::Drop => "DROP",
            Token::Table => "TABLE",
            Token::Index => "INDEX",
            Token::View => "VIEW",
            Token::Distinct => "DISTINCT",
            Token::All => "ALL",
            Token::Identifier => "<identifier>",
            Token::Number => "<number>",
            Token::String => "<string>",
            Token::Eq => "=",
            Token::Ne => "!=",
            Token::Lt => "<",
            Token::Gt => ">",
            Token::Le => "<=",
            Token::Ge => ">=",
            Token::Plus => "+",
            Token::Minus => "-",
            Token::Star => "*",
            Token::Slash => "/",
            Token::Percent => "%",
            Token::Concat => "||",
            Token::LParen => "(",
            Token::RParen => ")",
            Token::Comma => ",",
            Token::Semicolon => ";",
            Token::Dot => ".",
            Token::Eof => "<eof>",
        };
        write!(f, "{}", s)
    }
}
