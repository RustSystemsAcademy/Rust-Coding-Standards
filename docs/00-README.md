# Rust Coding Standards

This repository defines our shared **Rust coding standards**, including style,
structure, error handling, documentation, and use of tooling such as `rustfmt`
and Clippy.

The goal is to make our Rust code:

- **Consistent** across projects
- **Readable** to both new and experienced team members
- **Correct and robust** by default
- **Easy to review and maintain**

---

## Table of Contents

### 1. Foundation

- [Philosophy & Scope](docs/01-philosophy.md)
- [Formatting & Style](docs/02-formatting-and-style.md)
- [Naming Conventions](docs/03-naming-conventions.md)
- [Modules & Project Organization](docs/04-modules-and-organization.md)

### 2. Writing Robust Code

- [Error Handling](docs/05-error-handling.md)
- [Testing & Continuous Integration](docs/06-testing-and-ci.md)
- [Documentation Standards](docs/07-documentation.md)

### 3. Advanced Topics

- [Concurrency & Async](docs/08-concurrency-and-async.md)
- [Performance & Allocation](docs/09-performance-and-allocation.md)
- [Unsafe Code & Security](docs/10-unsafe-and-security.md)

---

## Tooling Expectations

All Rust projects that follow these standards **must**:

1. Use [`rustfmt`](https://github.com/rust-lang/rustfmt) for formatting  
   - Run via `cargo fmt`
2. Use [Clippy](https://github.com/rust-lang/rust-clippy) for linting  
   - Run via `cargo clippy --all-targets --all-features -- -D warnings`
3. Keep these configuration files in the project:
   - `rustfmt.toml` (shared base from this repo)
   - `clippy.toml` (shared base from this repo, where applicable)
4. Treat warnings as errors in CI where possible.

See [Testing & Continuous Integration](docs/06-testing-and-ci.md) for details.

---

## Example Code

The [`examples/`](examples/) directory contains a small Rust crate that
demonstrates our standards in practice:

- Module structure
- Naming
- Error handling patterns
- Documentation comments

You can use this as a reference or as a template for new projects.

---

## Contributing

If you want to propose a change to these standards:

1. Open an issue describing the motivation and impact.
2. Submit a PR that updates the relevant document(s) in `docs/`.
3. Include examples and rationale where appropriate.

See also: project-wide coding conventions for other languages and tools (if any).

---

## License

Specify your licensing terms here, for example:

This repository is licensed under the [MIT License](LICENSE).

---

## Continued Development

- Continue iterating on each of the sections
  - Tag specific rules in 01–04 with `[R]` / `[S]` annotations.
- Add a GitHub Actions workflow that enforces fmt, clippy, and tests for the examples/ crate, so this standards repo acts as a working reference project too.
- Add a small `./docs/ci-checklist.md` that translates profile `[G]/[R]/[S]` into specific CI jobs and lints.
- Add a `TEMPLATE-ARCHITECTURE.md` that has sections for:
  - Profile selection
  - Threat modeling (for `[R]`)
  - Safety case links (for `[S]`)
