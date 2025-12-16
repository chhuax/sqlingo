#!/bin/bash
# Development helper script

set -e

CMD=${1:-help}

case $CMD in
  test)
    echo "Running tests..."
    cargo test --all
    ;;
  
  bench)
    echo "Running benchmarks..."
    cargo bench
    ;;
  
  fmt)
    echo "Formatting code..."
    cargo fmt --all
    ;;
  
  lint)
    echo "Running clippy..."
    cargo clippy --all-targets --all-features -- -D warnings
    ;;
  
  check)
    echo "Checking project..."
    cargo check --all-targets --all-features
    ;;
  
  build)
    echo "Building project..."
    cargo build --release
    ;;
  
  doc)
    echo "Building documentation..."
    cargo doc --no-deps --open
    ;;
  
  clean)
    echo "Cleaning build artifacts..."
    cargo clean
    ;;
  
  ci)
    echo "Running CI pipeline..."
    cargo fmt --all -- --check
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test --all
    cargo build --release
    ;;
  
  help|*)
    echo "Usage: ./dev.sh [command]"
    echo ""
    echo "Commands:"
    echo "  test   - Run tests"
    echo "  bench  - Run benchmarks"
    echo "  fmt    - Format code"
    echo "  lint   - Run clippy"
    echo "  check  - Check project"
    echo "  build  - Build release"
    echo "  doc    - Build and open documentation"
    echo "  clean  - Clean build artifacts"
    echo "  ci     - Run full CI pipeline"
    echo "  help   - Show this help"
    ;;
esac
