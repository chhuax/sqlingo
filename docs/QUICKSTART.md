# Quick Start Guide

Welcome to Sqlingo! This guide will get you up and running in 5 minutes.

## Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))

## Installation

### As a Library

Add to your `Cargo.toml`:

```toml
[dependencies]
sqlingo = "0.1"
```

### As a CLI Tool

```bash
cargo install sqlingo
```

Or clone and build:

```bash
git clone https://github.com/yourusername/sqlingo.git
cd sqlingo
cargo build --release
# Binary will be in target/release/sqlingo
```

## Basic Usage

### 1. Simple Translation

```rust
use sqlingo::Translator;

fn main() {
    let pg_sql = "SELECT id, name FROM users WHERE status = 'active'";
    let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
    println!("{}", mysql_sql);
    // Output: SELECT id, name FROM users WHERE status = 'active'
}
```

### 2. Function Translation

```rust
use sqlingo::Translator;

fn main() {
    // PostgreSQL function to MySQL
    let pg_sql = "SELECT now(), current_date FROM logs";
    let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
    println!("{}", mysql_sql);
    // Output: SELECT NOW(), CURDATE() FROM logs
}
```

### 3. Identifier Translation

```rust
use sqlingo::Translator;

fn main() {
    // PostgreSQL double quotes to MySQL backticks
    let pg_sql = r#"SELECT "userId", "userName" FROM users"#;
    let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
    println!("{}", mysql_sql);
    // Output: SELECT `userId`, `userName` FROM users
}
```

### 4. Complex Queries

```rust
use sqlingo::Translator;

fn main() {
    let pg_sql = r#"
        SELECT u.id, u.name, COUNT(*) as cnt
        FROM users u
        WHERE u.status = 'active'
        GROUP BY u.id, u.name
        HAVING COUNT(*) > 10
        ORDER BY u.created_at DESC
        LIMIT 100
    "#;
    
    let mysql_sql = Translator::pg_to_mysql(pg_sql).unwrap();
    println!("{}", mysql_sql);
}
```

### 5. Error Handling

```rust
use sqlingo::{Translator, TranslateError};

fn main() {
    let pg_sql = "INVALID SQL";
    
    match Translator::pg_to_mysql(pg_sql) {
        Ok(mysql_sql) => println!("Success: {}", mysql_sql),
        Err(TranslateError::ParseError(e)) => {
            eprintln!("Parse error: {}", e);
        }
        Err(TranslateError::UnsupportedFeature(f)) => {
            eprintln!("Unsupported feature: {}", f);
        }
        Err(e) => eprintln!("Error: {:?}", e),
    }
}
```

## CLI Usage

### Basic Translation

```bash
# From stdin
echo "SELECT * FROM users" | sqlingo pg mysql

# From file
sqlingo pg mysql < input.sql > output.sql

# Or with explicit files
sqlingo pg mysql --input input.sql --output output.sql
```

### Examples

```bash
# PostgreSQL to MySQL
echo "SELECT now() FROM users" | sqlingo pg mysql
# Output: SELECT NOW() FROM users

# PostgreSQL to Oracle (planned)
echo "SELECT * FROM users LIMIT 10" | sqlingo pg oracle
# Output: SELECT * FROM users FETCH FIRST 10 ROWS ONLY

# PostgreSQL to DM (planned)
echo "SELECT * FROM users" | sqlingo pg dm
```

## What's Supported (v0.1)

✅ **Supported**
- SELECT statements (basic)
- WHERE clauses
- Basic operators (=, !=, <, >, <=, >=, AND, OR)
- Simple expressions
- Function calls (limited set)
- LIMIT/OFFSET
- ORDER BY
- GROUP BY/HAVING

⚠️ **In Progress**
- INSERT/UPDATE/DELETE
- JOIN operations
- Subqueries
- Window functions
- Complex expressions

❌ **Not Yet Supported**
- DDL statements (CREATE, ALTER, DROP)
- CTEs (WITH clauses)
- Advanced PostgreSQL features
- Stored procedures

## Common Patterns

### Pattern 1: Batch Translation

```rust
use sqlingo::Translator;

fn translate_batch(queries: Vec<&str>) -> Vec<String> {
    queries
        .iter()
        .filter_map(|sql| Translator::pg_to_mysql(sql).ok())
        .collect()
}

fn main() {
    let queries = vec![
        "SELECT * FROM users",
        "SELECT id FROM orders WHERE status = 'paid'",
    ];
    
    let translated = translate_batch(queries);
    for sql in translated {
        println!("{}", sql);
    }
}
```

### Pattern 2: Migration Helper

```rust
use sqlingo::Translator;
use std::fs;

fn migrate_sql_file(input_path: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let pg_sql = fs::read_to_string(input_path)?;
    let mysql_sql = Translator::pg_to_mysql(&pg_sql)?;
    fs::write(output_path, mysql_sql)?;
    Ok(())
}

fn main() {
    if let Err(e) = migrate_sql_file("pg_queries.sql", "mysql_queries.sql") {
        eprintln!("Migration failed: {}", e);
    }
}
```

## Performance Tips

1. **Reuse Strings**: Don't allocate new strings unnecessarily
2. **Batch Operations**: Translate multiple queries in one pass when possible
3. **Cache Results**: If translating the same query multiple times, cache it

## Next Steps

- Read the [Architecture Documentation](ARCHITECTURE.md)
- Check out [Examples](../examples/)
- See [Contributing Guide](../CONTRIBUTING.md)
- Report issues on [GitHub](https://github.com/yourusername/sqlingo/issues)

## Getting Help

- 📚 [Documentation](https://docs.rs/sqlingo)
- 💬 [GitHub Discussions](https://github.com/yourusername/sqlingo/discussions)
- 🐛 [Issue Tracker](https://github.com/yourusername/sqlingo/issues)

## Troubleshooting

### "Parse error: Unexpected token"
- Check that your SQL is valid PostgreSQL syntax
- Ensure all keywords are spelled correctly
- Check for missing or extra punctuation

### "Unsupported feature"
- Some PostgreSQL features are not yet implemented
- Check the roadmap in README.md
- Consider contributing the feature!

### Performance Issues
- Large queries may take time to parse
- Consider breaking into smaller queries
- Use the benchmark suite to measure performance

## What's Next?

Now that you know the basics, explore:
- Advanced examples in `examples/`
- Run benchmarks with `cargo bench`
- Contribute new dialects or features!

Happy translating! 🚀
