#!/bin/bash
set -e

echo "Setting up dev environment..."

if ! command -v cargo &> /dev/null; then
    echo "Installing rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source "$HOME/.cargo/env"
fi

rustup update stable

for tool in cargo-make cargo-watch cargo-audit cargo-outdated; do
    if ! command -v "$tool" &> /dev/null; then
        echo "Installing $tool..."
        cargo install "$tool"
    fi
done

cargo make setup
cargo build
cargo test

echo "Done. Run 'cargo make help' to see available commands."
