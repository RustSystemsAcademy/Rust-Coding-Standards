<!-- ./docs/06-testing-and-ci.md -->
# Testing and CI

Testing and CI enforce correctness, stability, and compliance with these standards.

## 6.1 Test Types

We distinguish:

- **Unit tests**
  - Close to individual functions or modules.
  - Validate local behavior and invariants.
- **Integration tests**
  - Located in `tests/` directory.
  - Exercise public APIs and cross-module flows.
- **Property-based tests** (optional)
  - Use crates like `proptest` to generate many random inputs to stress invariants.
- **End-to-end (E2E) / System tests**
  - Exercise realistic flows (e.g., “place trade”, “authorize payment”).

## 6.2 Layout and Conventions

- Put unit tests in the same module file under a `#[cfg(test)] mod tests { ... }` block.
- Put integration tests in the `tests/` directory as separate crates.
- Test names:
  - `fn test_<behavior>_<condition>()`.
- Tests must be deterministic and not rely on:
  - Wall-clock time without control.
  - External systems without mocking or clear contracts.

## 6.3 Coverage Expectations

- `[G]`:
  - Aim for “reasonable” coverage (e.g., 60–80%), focusing on core logic.
- `[R]`:
  - Define and track a **minimum coverage target** (e.g., 80%+) for critical crates.
  - Key behaviors (transaction processing, limits, risk) must be explicitly tested.
- `[S]`:
  - High coverage on safety-critical components (e.g., 90%+ line/branch coverage).
  - Coverage reports must be:
    - Generated in CI.
    - Reviewed as part of the safety case or certification evidence.

> Coverage numbers are a tool, not a goal by themselves: high coverage with bad tests is not acceptable.

## 6.4 Property-Based and Fuzz Testing

- `[G]`:
  - Recommended for parsers or complex logic.
- `[R]`:
  - Strongly recommended for:
    - Market data parsers.
    - Protocol handlers.
    - Financial calculation engines (e.g., pricing, risk).
- `[S]`:
  - Use property-based tests where invariants exist (“sum of probabilities = 1”, “never returns negative pressure”).
  - Fuzz parsers and protocol handlers to guard against malformed inputs.

## 6.5 CI Expectations

At a minimum, all projects must have CI that runs on each merge/pull request:

- `cargo fmt --check`
- `cargo clippy -- -D warnings`
- `cargo test --all --all-targets`

For `[R][S]` projects, CI should also include:

- Dependency and security checks:
  - `cargo audit`
  - `cargo deny` (for license and dependency policy).
- Optional:
  - Static analysis (e.g., Miri for unsafe-heavy code).
  - Performance benchmarks or regression checks on critical paths.

CI must fail when:

- Formatting is incorrect.
- Lints are violated.
- Tests fail.
- Security checks detect critical issues (or according to your risk policy).

## 6.6 Test Documentation

- `[R]`:
  - For major features, link tests to requirements or tickets (e.g., in test names or comments).
- `[S]`:
  - Maintain a mapping:
    - Requirement ID → tests that verify it.
  - Store this mapping in a machine-readable form (e.g., Markdown + IDs, or test attributes) to support certification.
