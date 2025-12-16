//! Sqlingo - A fast SQL translator between different dialects
//!
//! # Examples
//!
//! ```
//! use sqlingo::Translator;
//!
//! let pg_sql = r#"SELECT "userId" FROM users WHERE id > 100 LIMIT 10"#;
//! let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
//! ```

pub mod ast;
pub mod error;
pub mod lexer;
pub mod parser;
pub mod translator;
pub mod visitor;

// Re-export main types
pub use error::{ParseError, TranslateError};
pub use translator::Translator;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_translation() {
        let pg_sql = "SELECT id FROM users";
        let result = Translator::pg_to_mysql(pg_sql);
        assert!(result.is_ok());
    }
}
