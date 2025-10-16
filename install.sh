#!/bin/bash
# Installation script for bot

set -e

echo "Installing bot..."

# Build the binary
cargo build --release

# Install binary
sudo cp target/release/bot /usr/local/bin/

# Install man page
sudo mkdir -p /usr/local/share/man/man1
sudo cp bot.1 /usr/local/share/man/man1/
sudo mandb 2>/dev/null || true

# Verify installation
if command -v bot &> /dev/null; then
    echo "✓ bot installed successfully!"
    echo "  Binary: /usr/local/bin/bot"
    echo "  Man page: /usr/local/share/man/man1/bot.1"
    echo ""
    echo "Try: man bot"
    echo "     bot help"
else
    echo "✗ Installation failed"
    exit 1
fi
