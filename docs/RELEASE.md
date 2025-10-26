# Release Guide
1. Run one of the following commands
  `cargo make bump-ver patch   # or p`
  `cargo make bump-ver minor   # or m`
  `cargo make bump-ver major   # or M`
2. Write about your change in CHANGELOG.md
3. Commit and create a PR to develop
4. Merge develop to master - GitHub Actions will automatically create the tag
5. Release build will run automatically when the tag creation is detected 
