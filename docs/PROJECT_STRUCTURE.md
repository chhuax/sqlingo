# Sqlingo Project Structure

```
sqlingo/
├── Cargo.toml                 # Project configuration
├── LICENSE                    # Apache 2.0 license
├── README.md                  # Project overview
├── CONTRIBUTING.md            # Contribution guidelines
├── CHANGELOG.md               # Version history
├── SECURITY.md                # Security policy
├── dev.sh                     # Development helper script
│
├── .github/
│   └── workflows/
│       └── ci.yml             # GitHub Actions CI/CD
│
├── .cargo/
│   └── config.toml            # Cargo configuration
│
├── docs/
│   └── ARCHITECTURE.md        # Architecture documentation
│
├── src/
│   ├── lib.rs                 # Library entry point
│   ├── main.rs                # CLI tool entry point
│   ├── error.rs               # Error types
│   │
│   ├── lexer/
│   │   ├── mod.rs
│   │   ├── token.rs           # Token definitions
│   │   ├── char_types.rs      # Character classification
│   │   └── pg_lexer.rs        # PostgreSQL lexer
│   │
│   ├── ast/
│   │   ├── mod.rs
│   │   ├── expr.rs            # Expression AST nodes
│   │   └── statement.rs       # Statement AST nodes
│   │
│   ├── parser/
│   │   ├── mod.rs
│   │   └── pg_parser.rs       # PostgreSQL parser
│   │
│   ├── visitor/
│   │   ├── mod.rs
│   │   ├── visitor_trait.rs   # Visitor trait definition
│   │   └── mysql_visitor.rs   # MySQL output visitor
│   │
│   └── translator/
│       └── mod.rs             # High-level API
│
├── benches/
│   └── parse_benchmark.rs     # Performance benchmarks
│
└── examples/
    ├── README.md
    └── basic_translation.rs   # Usage examples
```

## Key Files

### Core Implementation
- **src/lexer/pg_lexer.rs**: Hand-written tokenizer (500 lines)
- **src/parser/pg_parser.rs**: Recursive descent parser (600 lines)
- **src/visitor/mysql_visitor.rs**: MySQL SQL generator (300 lines)

### Public API
- **src/lib.rs**: Library exports
- **src/translator/mod.rs**: Main translation API
- **src/main.rs**: Command-line tool

### Configuration
- **Cargo.toml**: Dependencies and metadata
- **.github/workflows/ci.yml**: Automated testing
- **dev.sh**: Development shortcuts

### Documentation
- **README.md**: Quick start guide
- **docs/ARCHITECTURE.md**: Detailed design
- **CONTRIBUTING.md**: How to contribute
- **examples/**: Usage examples

## Quick Start

```bash
# Run tests
cargo test

# Run benchmarks
cargo bench

# Build release
cargo build --release

# Try examples
cargo run --example basic_translation

# Or use dev script
./dev.sh test
./dev.sh build
```
