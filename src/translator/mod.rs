//! SQL Translator - Main API

use crate::error::TranslateResult;
use crate::parser::PgParser;
use crate::visitor::{MySqlVisitor, Visitor};

pub struct Translator;

impl Translator {
    /// Translate PostgreSQL SQL to MySQL
    pub fn pg_to_mysql(sql: &str) -> TranslateResult<String> {
        let mut parser = PgParser::new(sql)?;
        let ast = parser.parse()?;

        let mut visitor = MySqlVisitor::new();
        visitor.visit_statement(&ast);

        Ok(visitor.get_output())
    }

    /// Translate PostgreSQL SQL to Oracle (placeholder)
    pub fn pg_to_oracle(sql: &str) -> TranslateResult<String> {
        let mut parser = PgParser::new(sql)?;
        let _ast = parser.parse()?;

        // TODO: Implement Oracle visitor
        Ok("/* Oracle translation not yet implemented */".to_string())
    }

    /// Translate PostgreSQL SQL to DM (达梦) (placeholder)
    pub fn pg_to_dm(sql: &str) -> TranslateResult<String> {
        let mut parser = PgParser::new(sql)?;
        let _ast = parser.parse()?;

        // TODO: Implement DM visitor
        Ok("/* DM translation not yet implemented */".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select() {
        let pg_sql = "SELECT id, name FROM users";
        let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
        assert_eq!(mysql_sql, "SELECT id, name FROM users");
    }

    #[test]
    fn test_select_with_where() {
        let pg_sql = "SELECT * FROM users WHERE id > 100";
        let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
        assert_eq!(mysql_sql, "SELECT * FROM users WHERE id > 100");
    }

    #[test]
    fn test_function_translation() {
        let pg_sql = "SELECT now() FROM dual";
        let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
        assert_eq!(mysql_sql, "SELECT NOW() FROM dual");
    }
}
