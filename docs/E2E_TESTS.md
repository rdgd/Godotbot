# End-to-End Tests 

## Running Tests

### Run all tests
```bash
cargo test
```

### Run a specific test file
```bash
cargo test --test e2e_init
cargo test --test e2e_install
```

### Run a specific test
```bash
cargo test test_init_creates_botfile
```

### Run tests with output
```bash
cargo test -- --nocapture
```

### Run tests in parallel (default)
```bash
cargo test
```

### Run tests sequentially
```bash
cargo test -- --test-threads=1
```

## Dependencies

The tests use the following crates:
- **assert_cmd** - Test CLI applications
- **predicates** - Flexible assertions for command output
- **assert_fs** - Temporary filesystem fixtures

## Contributing

When adding new tests, please observe the following rules:
1. Follow the existing naming convention (`test_<command>_<scenario>`)
2. Use `TestContext` for isolation
3. Add assertions for both success and failure cases
4. Update this README with new test descriptions
5. Keep tests focused and single-purpose
(Thank you!)
