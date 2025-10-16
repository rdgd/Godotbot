# Release Guide

## Creating a New Release

1. Update version in `Cargo.toml`
2. Update version in `bot.1` man page (TH line)
3. Update `CHANGELOG.md` (or create one)
4. Commit changes
5. Create and push tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```

GitHub Actions will automatically:
- Build for Linux (x86_64)
- Build for macOS (x86_64 and ARM64)
- Build for Windows (x86_64)
- Create a release with binaries attached

## Manual Release Build

If you need to build locally:

```bash
# Build release binary
cargo build --release

# Binary will be at:
target/release/bot

# Test it includes man page:
strings target/release/bot | grep -A2 "\.TH BOT"
```

## Distribution Notes

The binary is **self-contained**:
- ✓ Man page embedded (use `bot install-completions`)
- ✓ No external dependencies
- ✓ Static linking where possible

Users only need:
1. Download binary
2. Make executable
3. Move to PATH
4. Run `sudo bot install-completions`

## File Size

Expect ~5-10MB per binary (unstripped). The man page adds ~3KB.
