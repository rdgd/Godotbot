# Release Guide

## Release Steps

1. **Bump the version**:
   ```bash
   cargo make bump-ver -- patch   # or p, minor/m, or major/M
   ```

2. **Review and edit CHANGELOG.md** (the script creates the sections for you)

3. **Commit**:
   ```bash
   git add -A && git commit -m "Bump version to X.Y.Z"
   ```
   The post-commit hook will automatically create a git tag with the changelog entry.

4. **Push** (include tags to trigger the release):
   ```bash
   git push --follow-tags
   ```

5. GitHub Actions will automatically build and publish the release.

## How It Works

- The post-commit hook (`.githooks/post-commit`) detects version changes in `Cargo.toml`
- When detected, it automatically creates an annotated git tag with the changelog entry
- Pushing the tag triggers the release workflow (`.github/workflows/release.yml`)
- The release workflow builds and publishes the release

## Troubleshooting

### Tag already exists
Delete it and recommit:
```bash
git tag -d vX.Y.Z
git commit --amend --no-edit
```

### No tag was created
- Check that Cargo.toml version was actually changed
- Verify git hooks are installed: `git config core.hooksPath` should show `.githooks`
- Run `cargo make install-hooks` if needed 
