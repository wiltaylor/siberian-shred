# Launch the native game. All game assets are embedded.
[default]
run:
    cargo run --locked --release

# Build docs/, the GitHub Pages ZIP and the offline HTML game.
web:
    rustup target add wasm32-unknown-unknown
    # Keep local home paths out of the published WebAssembly binary.
    cargo build --locked --release --target wasm32-unknown-unknown --target-dir target --config "target.wasm32-unknown-unknown.rustflags=['--remap-path-prefix=$HOME=/build']"
    python3 tools/package.py

alias wasm := web

# Preview the existing web build. Use "just serve 9000" for a different port.
serve port="8080":
    python3 -m http.server {{port}} --bind 127.0.0.1 --directory docs

# Regenerate the site and try it locally.
play-web: web serve

# Run deterministic simulation tests and static checks.
check:
    cargo fmt --check
    cargo test --locked
    cargo clippy --locked --all-targets -- -D warnings
    cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
