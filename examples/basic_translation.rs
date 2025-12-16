use sqlingo::Translator;

fn main() {
    // Example 1: Simple SELECT
    let pg_sql = "SELECT id, name FROM users";
    match Translator::pg_to_mysql(pg_sql) {
        Ok(mysql_sql) => println!("MySQL: {}", mysql_sql),
        Err(e) => eprintln!("Error: {:?}", e),
    }

    // Example 2: SELECT with WHERE
    let pg_sql = "SELECT * FROM users WHERE status = 'active' AND age > 18";
    match Translator::pg_to_mysql(pg_sql) {
        Ok(mysql_sql) => println!("MySQL: {}", mysql_sql),
        Err(e) => eprintln!("Error: {:?}", e),
    }

    // Example 3: Function translation
    let pg_sql = "SELECT now(), current_date FROM dual";
    match Translator::pg_to_mysql(pg_sql) {
        Ok(mysql_sql) => println!("MySQL: {}", mysql_sql),
        Err(e) => eprintln!("Error: {:?}", e),
    }

    // Example 4: WITH LIMIT
    let pg_sql = "SELECT id FROM users ORDER BY id LIMIT 10 OFFSET 20";
    match Translator::pg_to_mysql(pg_sql) {
        Ok(mysql_sql) => println!("MySQL: {}", mysql_sql),
        Err(e) => eprintln!("Error: {:?}", e),
    }
}
