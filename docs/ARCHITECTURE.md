# Architecture

## Overview

Sqlingo is designed as a high-performance SQL translator with a focus on simplicity and extensibility.

```
┌─────────────────────────────────────────────────────┐
│                   User Input                         │
│                  (SQL String)                        │
└────────────────────┬────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────┐
│                    Lexer                             │
│   Tokenizes SQL into stream of tokens               │
│   - Hand-written for performance                    │
│   - Zero-copy string slicing                        │
│   - FNV hash for keyword matching                   │
└────────────────────┬────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────┐
│                   Parser                             │
│   Builds Abstract Syntax Tree (AST)                 │
│   - Recursive descent parsing                       │
│   - Operator precedence handling                    │
│   - Type-safe AST nodes                             │
└────────────────────┬────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────┐
│                AST (Statement)                       │
│   Structured representation of SQL                  │
│   - SelectStatement                                 │
│   - InsertStatement                                 │
│   - Expressions                                     │
└────────────────────┬────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────┐
│                  Visitor                             │
│   Traverses AST and generates target SQL            │
│   - MySqlVisitor                                    │
│   - OracleVisitor (planned)                        │
│   - DmVisitor (planned)                            │
└────────────────────┬────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────┐
│                Output SQL String                     │
│              (Target Dialect)                        │
└─────────────────────────────────────────────────────┘
```

## Components

### 1. Lexer (`src/lexer/`)
- **Character Types** (`char_types.rs`): Fast character classification
- **PostgreSQL Lexer** (`pg_lexer.rs`): Tokenization logic
- **Tokens** (`token.rs`): Token type definitions

**Design Principles:**
- Zero-copy: Returns string slices instead of allocating new strings
- Inline functions: Extensive use of `#[inline(always)]` for hot paths
- Hash-based keyword matching: FNV-1a hash for O(1) keyword lookup

### 2. AST (`src/ast/`)
- **Expressions** (`expr.rs`): Expression node types
- **Statements** (`statement.rs`): Statement node types

**Design Principles:**
- Enum-based: Rust enums for type safety
- Boxed recursion: Use `Box<>` for recursive structures
- Cloneable: All AST nodes implement `Clone`

### 3. Parser (`src/parser/`)
- **PostgreSQL Parser** (`pg_parser.rs`): Recursive descent parser

**Design Principles:**
- Precedence climbing: Proper operator precedence handling
- Error recovery: Clear error messages with position information
- Extensible: Easy to add new SQL constructs

### 4. Visitor (`src/visitor/`)
- **Visitor Trait** (`visitor_trait.rs`): Abstract visitor interface
- **MySQL Visitor** (`mysql_visitor.rs`): MySQL SQL generation

**Design Principles:**
- Trait-based: Polymorphic visitor implementations
- Dialect-specific: Each dialect has its own visitor
- String building: Efficient string concatenation

### 5. Translator (`src/translator/`)
- High-level API for SQL translation

**Design Principles:**
- Simple API: One function per translation direction
- Error handling: Comprehensive error types
- Composable: Easy to chain with other operations

## Performance Optimizations

### Based on Alibaba Druid's Design

1. **Hand-written Lexer**: Avoids parser generator overhead
2. **Inline Functions**: Critical path functions are always inlined
3. **Zero-copy Strings**: Use `&str` slices instead of `String`
4. **FNV Hash**: Fast hash function for keyword matching
5. **Single-pass Parsing**: No intermediate representations

### Rust-specific Optimizations

1. **Compile-time Guarantees**: No runtime checks needed
2. **Stack Allocation**: Small structures on stack
3. **LLVM Optimizations**: Benefit from aggressive inlining
4. **No GC**: Deterministic memory management

## Extensibility

### Adding a New Dialect

1. Create a new visitor in `src/visitor/`
2. Implement the `Visitor` trait
3. Handle dialect-specific translations
4. Add to `Translator` API

### Adding New SQL Features

1. Extend AST types in `src/ast/`
2. Update parser in `src/parser/`
3. Update all visitors
4. Add tests

## Testing Strategy

- **Unit Tests**: Each module has comprehensive tests
- **Integration Tests**: End-to-end translation tests
- **Benchmarks**: Performance regression detection
- **Fuzz Testing**: (Planned) Random SQL generation

## Future Enhancements

- [ ] Parallel parsing for multi-statement inputs
- [ ] AST caching for repeated translations
- [ ] WASM compilation for browser usage
- [ ] C FFI for integration with other languages
