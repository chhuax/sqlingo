# Contributing to Sqlingo

First off, thank you for considering contributing to Sqlingo! 🎉

## Code of Conduct

This project and everyone participating in it is governed by our Code of Conduct. By participating, you are expected to uphold this code.

## How Can I Contribute?

### Reporting Bugs

Before creating bug reports, please check existing issues. When you create a bug report, include as many details as possible:

- Use a clear and descriptive title
- Describe the exact steps to reproduce the problem
- Provide the SQL input that caused the issue
- Describe the behavior you observed and what you expected
- Include Rust version and OS information

### Suggesting Enhancements

Enhancement suggestions are tracked as GitHub issues. When creating an enhancement suggestion:

- Use a clear and descriptive title
- Provide a detailed description of the suggested enhancement
- Explain why this enhancement would be useful

### Pull Requests

1. Fork the repo and create your branch from `main`
2. Add tests for any new functionality
3. Ensure the test suite passes
4. Make sure your code follows the existing style (run `cargo fmt`)
5. Run `cargo clippy` and fix any warnings
6. Write a clear commit message

## Development Setup

```bash
# Clone your fork
git clone https://github.com/yourusername/sqlingo.git
cd sqlingo

# Create a branch
git checkout -b feature/your-feature-name

# Make your changes and test
cargo test
cargo fmt
cargo clippy

# Run benchmarks
cargo bench

# Commit and push
git commit -m "Add your feature"
git push origin feature/your-feature-name
```

## Style Guide

- Follow Rust conventions and idioms
- Use meaningful variable and function names
- Add comments for complex logic
- Keep functions focused and small
- Write tests for new features

## Testing

- Write unit tests for new functions
- Add integration tests for new features
- Include SQL test cases that cover edge cases
- Ensure all tests pass before submitting PR

## Commit Messages

- Use the present tense ("Add feature" not "Added feature")
- Use the imperative mood ("Move cursor to..." not "Moves cursor to...")
- Limit the first line to 72 characters
- Reference issues and pull requests liberally

Example:
```
Add PostgreSQL INTERVAL translation for MySQL

- Convert INTERVAL 'N days' to DATE_SUB() function
- Handle various time units (days, hours, minutes)
- Add test cases for interval translation

Fixes #123
```

## Questions?

Feel free to open an issue with your question!
