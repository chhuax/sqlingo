# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability within Sqlingo, please send an email to [security@example.com]. All security vulnerabilities will be promptly addressed.

Please do not open public issues for security vulnerabilities.

## Security Considerations

### SQL Injection

Sqlingo is a **parser and translator only**. It does not execute SQL queries. However:

- Always validate and sanitize user input before parsing
- Do not use user input directly in SQL without proper escaping
- Use parameterized queries in your application

### Denial of Service

- Very large SQL inputs may consume significant memory during parsing
- Consider setting input size limits in production environments
- Use timeouts for parsing operations

### Code Execution

- Sqlingo does not execute arbitrary code
- All parsing is done in safe Rust with no unsafe blocks in core functionality
