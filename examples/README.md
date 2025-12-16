# Sqlingo Examples

This directory contains example usage of Sqlingo.

## Basic Translation

```rust
use sqlingo::Translator;

fn main() {
    // Simple SELECT
    let pg_sql = "SELECT id, name FROM users WHERE status = 'active'";
    let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
    println!("{}", mysql_sql);
    
    // With functions
    let pg_sql = "SELECT now(), user_id FROM logs";
    let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
    println!("{}", mysql_sql);
}
```

## Advanced Features

See individual example files for more usage patterns.
