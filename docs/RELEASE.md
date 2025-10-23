# Release Guide
1. Run one of the following commands 
  `cargo make bump-ver patch   # or p`
  `cargo make bump-ver minor   # or m`
  `cargo make bump-ver major   # or M`
2. Write about your change in CHANGELOG.md
3. Commit - Pre-commit hook will detect that you are intending to release, and tag for you.
5. Push --tags - GH action will attempt a release build. 
