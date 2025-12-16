use criterion::{black_box, criterion_group, criterion_main, Criterion};
use sqlingo::Translator;

fn bench_parse_simple_select(c: &mut Criterion) {
    let sql = "SELECT id, name FROM users WHERE id > 100";

    c.bench_function("parse_simple_select", |b| {
        b.iter(|| {
            Translator::pg_to_mysql(black_box(sql)).unwrap();
        });
    });
}

fn bench_parse_complex_select(c: &mut Criterion) {
    let sql = r#"
        SELECT u.id, u.name, COUNT(*) as cnt
        FROM users u
        LEFT JOIN orders o ON u.id = o.user_id
        WHERE u.status = 'active' AND u.created_at > now()
        GROUP BY u.id, u.name
        HAVING COUNT(*) > 10
        ORDER BY u.created_at DESC
        LIMIT 100 OFFSET 0
    "#;

    c.bench_function("parse_complex_select", |b| {
        b.iter(|| {
            Translator::pg_to_mysql(black_box(sql)).unwrap();
        });
    });
}

criterion_group!(benches, bench_parse_simple_select, bench_parse_complex_select);
criterion_main!(benches);
