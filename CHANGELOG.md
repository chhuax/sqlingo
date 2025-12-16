# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project setup
- PostgreSQL lexer with hand-written tokenization
- Basic AST definitions for SELECT statements
- Recursive descent parser for PostgreSQL
- MySQL output visitor for SELECT translation
- Basic function name translation (now(), current_date, etc.)
- CLI tool for command-line translation
- Comprehensive test suite
- Benchmark suite using Criterion
- GitHub Actions CI/CD pipeline

### In Progress
- INSERT/UPDATE/DELETE statement support
- JOIN operations
- Subqueries
- Window functions
- Oracle output visitor
- DM (达梦) output visitor

## [0.1.0] - TBD

### Added
- First public release
- PostgreSQL to MySQL translation for basic SELECT statements
