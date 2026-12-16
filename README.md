# light-octave-kit

![CI](https://img.shields.io/github/actions/workflow/status/curquizaujr/light-octave-kit/ci.yml?branch=main&label=CI) ![Rust](https://img.shields.io/badge/rust-1.70+-DEA584) ![License](https://img.shields.io/github/license/curquizaujr/light-octave-kit?color=blue) ![Version](https://img.shields.io/badge/version-3.8.7-green)

light-octave-kit is a Rust command-line tool for high-throughput text transformation. It reads files, trims whitespace, adds line numbers, and writes formatted output. Powered by Clap for argument parsing, Rayon for parallelism, and Serde for structured config. Includes unit tests and assert_cmd integration tests.

## Table of Contents

- [Features](#features)
- [Prerequisites](#prerequisites)
- [Installation](#installation)
- [Usage](#usage)
- [Project Structure](#project-structure)
- [Running Tests](#running-tests)
- [Contributing](#contributing)
- [Changelog](#changelog)
- [License](#license)

## Features

- 100% safe Rust -- no unsafe blocks
- Stdin support: `cat file.txt | light-octave-kit --output -`
- Verbose mode with timing (Instant::now/elapsed) and line count
- Clap derive macros for ergonomic CLI arguments (--input, --output, --verbose)
- Serde Serialize/Deserialize for structured configuration (Config struct)
- Rayon-powered parallel line processing for large files

## Philosophy

light-octave-kit was built with the following principles:

- **Simplicity**: Minimal dependencies, clear code, easy to understand and modify
- **Correctness**: Comprehensive tests, type safety, and proper error handling
- **Performance**: Efficient algorithms, minimal overhead, fast startup
- **Maintainability**: Clean structure, documentation, and consistent code style

The goal is to provide a solid foundation that you can build upon, not a black box you have to work around.

## Prerequisites

- Rust 1.70 or higher (stable toolchain)
- Cargo (included with Rust)

## Installation

```bash
cargo install light_octave_kit
# or from source
git clone https://github.com/curquizaujr/light-octave-kit.git
cd light-octave-kit && cargo build --release
```

## Usage

```bash
# Process a file with default settings
light_octave_kit --input file.txt --output result.txt

# With verbose output and line numbering
light_octave_kit -v --input file.txt
# => Processed 42 lines
# => Done in 1.23ms

# Process from stdin
cat file.txt | light_octave_kit --output -
```

## Project Structure

```
light-octave-kit/
├── src/main.rs
├── tests/integration_test.rs
├── Cargo.toml
├── README.md  LICENSE  CHANGELOG.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md
├── .github/
│   ├── workflows/ci.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md
│   │   └── feature_request.md
│   └── PULL_REQUEST_TEMPLATE.md
└── .gitignore
```

## Running Tests

```bash
cargo test
# with output
cargo test -- --nocapture
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

Quick start:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes and run tests (see [Running Tests](#running-tests) above)
4. Commit with a clear message: `git commit -am 'Add: my feature'`
5. Push to your fork: `git push origin feature/my-feature`
6. Open a Pull Request

Please ensure all tests pass before submitting a pull request.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for a list of changes and version history.

## License

This project is licensed under the GPL-3.0 -- see the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 nina li.
