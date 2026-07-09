_default:
    @just --list

docs-generate:
    cargo run --bin gen_docs

docs-build: docs-generate
    mdbook build docs/book

docs-serve: docs-generate
    mdbook serve docs/book

check:
    cargo +nightly fmt
    cargo sort -w
    cargo build
    cargo doc --no-deps --document-private-items
    cargo clippy --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
    cargo +nightly fmt --check
