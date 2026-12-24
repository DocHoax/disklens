# Contributing to DiskLens

Thank you for your interest in contributing to DiskLens! We welcome bug reports, feature requests, documentation improvements, and code contributions.

---

## Code of Conduct & Development Principles

- **Simplicity & Performance**: Keep code clean, explicit, and performant. Avoid unnecessary runtime dependencies.
- **Safety**: DiskLens is a non-destructive analytical tool. Never introduce file-deletion or destructive operations.
- **Cross-Platform Compatibility**: Ensure changes work correctly across Linux, macOS, and Windows.

---

## Development Prerequisites

- [Rust & Cargo](https://rustup.rs/) (edition 2024 / stable toolchain).
- Git.

---

## Getting Started

1. **Clone the repository**:
   ```bash
   git clone https://github.com/DocHoax/disklens.git
   cd disklens
   ```

2. **Create a feature branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```

3. **Build the project (Debug)**:
   ```bash
   cargo build
   ```

---

## Local Validation & Quality Checks

Before submitting a pull request, ensure your changes pass all local verification checks identical to our CI pipeline:

### 1. Code Formatting
Check formatting across all files:
```bash
cargo fmt -- --check
```
To automatically format code:
```bash
cargo fmt
```

### 2. Static Analysis / Lints
Run Clippy with strict warnings denied:
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

### 3. Automated Test Suite
Run unit, integration, and diagnostic tests:
```bash
cargo test
```

### 4. Release Build
Verify that a release build compiles successfully:
```bash
cargo build --release
```

---

## CI/CD Pipeline & Matrix

DiskLens uses GitHub Actions for continuous integration across three platform jobs:
- **`ubuntu-latest`** (Linux x86_64)
- **`macos-latest`** (macOS x86_64 / ARM64)
- **`windows-latest`** (Windows x86_64 MSVC)

The CI pipeline runs:
1. Formatting check (`cargo fmt`)
2. Clippy check (`cargo clippy`)
3. Diagnostic probe tests (`windows_diagnostic`)
4. Full test suite (`cargo test`)
5. Release build (`cargo build --release`)

Ensure your changes do not introduce warnings or failing tests on any platform.

---

## Submitting a Pull Request

1. Push your feature branch to your fork or branch on GitHub.
2. Open a Pull Request against the `main` branch.
3. Ensure all CI checks pass successfully.
4. Provide a clear description of the problem solved, implementation details, and verification performed.

---

## License

By contributing to DiskLens, you agree that your contributions will be licensed under the [MIT License](LICENSE).
