[private]
default:
    @just --list

build:
    uv build --wheel

fmt:
    cargo fmt
    uv run ruff format

check:
    cargo fmt --check
    PYO3_PYTHON="$(uv python find)" cargo clippy --locked --all-features --all-targets -- -D warnings
    uv run ruff format --check
    uv run ruff check
    uv run pyright

test:
    cargo test --locked
    uv run python -m unittest discover -s tests
