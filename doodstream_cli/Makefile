.PHONY: build test test-lib test-integration test-with-api clean

# Default target
all: build

# Build the project in release mode
build:
	cargo build --release

# Run all tests
test:
	cargo test

# Run only library tests
test-lib:
	cargo test --lib

# Run only integration tests
test-integration:
	cargo test --test cli_integration --test api_tests --test cli_tests

# Run tests that require API key
test-with-api:
	cargo test -- --ignored

# Clean the project
clean:
	cargo clean

# Install the binary
install:
	cargo install --path .

# Generate documentation
docs:
	cargo doc --no-deps --open
