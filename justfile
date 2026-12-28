REPO := justfile_directory()
SERVER := REPO / "server"
SERVER_MANIFEST := SERVER / "Cargo.toml"
TEST_ENV := REPO / "test-env"

# Show available tasks
default:
    @just --list

# One-time setup after cloning: install git hooks (needs `cog`: cargo install cocogitto --locked)
setup:
    @command -v cog >/dev/null || { echo "cog not found: cargo install cocogitto --locked"; exit 1; }
    cog install-hook --all --overwrite

# Fast compile check of the server
check:
    cargo check --manifest-path {{SERVER_MANIFEST}} --all-targets

# Build the optimized server binary (see server/target/release/rummarium)
build:
    cargo build --manifest-path {{SERVER_MANIFEST}} --release

# Run all server tests
test:
    cargo test --manifest-path {{SERVER_MANIFEST}}

# Check formatting and lints
lint:
    cargo fmt --manifest-path {{SERVER_MANIFEST}} --check
    cargo clippy --manifest-path {{SERVER_MANIFEST}} --all-targets -- -D warnings

# Format the server code
fmt:
    cargo fmt --manifest-path {{SERVER_MANIFEST}}

# Generate a synthetic library of empty files for timing (DIR must not exist)
gen-tree DIR=(SERVER / "target/synthetic-tree") FILES="500000":
    cargo run --manifest-path {{SERVER_MANIFEST}} --release --example gen_tree -- {{DIR}} {{FILES}}

# Run the server in test-env/
dev-server *ARGS="run":
    cd {{TEST_ENV}} && cargo run --manifest-path {{SERVER_MANIFEST}} -- {{ARGS}}
