_default:
    @just --list

check:
    cargo +nightly fmt
    cargo sort -w
    cargo build
    cargo doc --no-deps --document-private-items
    cargo clippy --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
    cargo +nightly fmt --check
