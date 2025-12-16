use sqlingo::Translator;
use std::io::{self, Read};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        print_usage();
        return;
    }

    let from_dialect = &args[1];
    let to_dialect = &args[2];

    // Read SQL from stdin
    let mut sql = String::new();
    io::stdin().read_to_string(&mut sql).expect("Failed to read from stdin");

    let result = match (from_dialect.as_str(), to_dialect.as_str()) {
        ("pg", "mysql") | ("postgresql", "mysql") => Translator::pg_to_mysql(&sql),
        ("pg", "oracle") | ("postgresql", "oracle") => Translator::pg_to_oracle(&sql),
        ("pg", "dm") | ("postgresql", "dm") => Translator::pg_to_dm(&sql),
        _ => {
            eprintln!("Unsupported dialect pair: {} -> {}", from_dialect, to_dialect);
            print_usage();
            return;
        }
    };

    match result {
        Ok(translated) => println!("{}", translated),
        Err(e) => eprintln!("Translation error: {:?}", e),
    }
}

fn print_usage() {
    eprintln!("Usage: sqlingo <from-dialect> <to-dialect> < input.sql");
    eprintln!();
    eprintln!("Supported dialects:");
    eprintln!("  pg, postgresql - PostgreSQL");
    eprintln!("  mysql          - MySQL");
    eprintln!("  oracle         - Oracle Database");
    eprintln!("  dm             - DM (达梦数据库)");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  echo 'SELECT now()' | sqlingo pg mysql");
    eprintln!("  sqlingo pg oracle < query.sql");
}
