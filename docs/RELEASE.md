# Release Guide

## Creating a New Release

1. Run one of the following commands 
  `cargo make bump-ver -- patch   # or p`
  `cargo make bump-ver -- minor   # or m`
  `cargo make bump-ver -- major   # or M`
2. Write about your change in CHANGELOG.md
3. Commit and push (gh actions will detect that you are intending to release, and tag, build, and release automatically)

```bash
git tag v0.1.0
git push origin v0.1.0
```
