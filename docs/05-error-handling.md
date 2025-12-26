<!-- ./docs/05-error-handling.md -->
# Error Handling

Good error handling is central to reliability, diagnosability, and safety.

This section defines how to use `Result`, panics, and error types across profiles.

## 5.1 Principles

- Errors must be:
  - **Explicit**: Prefer `Result<T, E>` over side effects or global flags.
  - **Actionable**: Error messages should help an operator or developer understand what to do.
  - **Containable**: Failures should be bounded to the smallest reasonable scope.

## 5.2 Result vs Panic

- **Result (`Result<T, E>`)**
  - Use for **recoverable** conditions:
    - I/O failures
    - Invalid input
    - External service errors
  - Dominant pattern for library and service code.

- **Panics**
  - `[G]` Allowed in:
    - Clearly non-recoverable programming errors (e.g., `unreachable!()` in truly unreachable branches).
    - Initialization code where failure prevents the system from starting at all.
  - `[R]` & `[S]`:
    - **Rule:** No panics in normal operational paths.  
      - Forbid `unwrap`, `expect`, and index operations that may panic in production code.
      - Use `?` + `Result` or explicit error handling instead.
    - Only allow panics in:
      - Top-level initialization.
      - Clearly documented “fail-fast” boundaries where immediate termination is safer than continued execution.

## 5.3 `anyhow` vs Custom Error Types

- **Application / binary crates**:
  - `[G]` May use `anyhow::Error` for top-level error aggregation.
  - `[R][S]` Prefer **domain-specific error enums** to:
    - Distinguish between failure modes.
    - Enable structured logging and alerting.

- **Library crates**:
  - Prefer `thiserror`-style enums for public error types, e.g.:

    ```rust
    #[derive(thiserror::Error, Debug)]
    pub enum ConfigError {
        #[error("missing configuration key: {0}")]
        MissingKey(String),

        #[error("invalid value for {key}: {reason}")]
        InvalidValue {
            key: String,
            reason: String,
        },

        #[error("I/O error loading config: {0}")]
        Io(#[from] std::io::Error),
    }
    ```

## 5.4 Guidelines for `unwrap`, `expect`, and Indexing

- **General rule**:
  - `unwrap`, `expect`, `.index()` (e.g., `vec[i]`) must not be used in code compiled for production **unless**:
    - They are proven safe (e.g., `i < vec.len()` guaranteed by prior checks) **and**
    - A code comment explains the invariant.

- `[R][S]`:
  - **Rule:** Forbid `unwrap`, `expect`, and unchecked indexing in production code via Clippy or custom lints.
  - If invariants are truly guaranteed, prefer:
    - Pattern matching with exhaustive coverage.
    - `get()` + explicit error handling, or `expect` with a **clear, operationally meaningful** message in initialization code only.

## 5.5 Error Messages and Logging

- Error messages should:
  - Explain **what failed**, **why**, and (when possible) **what to do next**.
  - Avoid leaking secrets (keys, passwords, tokens) into logs.

- `[R]`:
  - Errors in financial transaction paths must be logged with:
    - A unique error code.
    - Correlation ID / trace ID.
    - Sufficient context to reconstruct the business event.

- `[S]`:
  - Each safety-critical failure mode should:
    - Map to a documented safety requirement or hazard mitigation.
    - Be testable (e.g., via fault-injection tests).

## 5.6 Error Propagation Strategy

For each major component, document:

- Which errors are:
  - **Retried** (e.g., transient network failure).
  - **Degraded** (e.g., optional feature unavailable).
  - **Fail-stop** (e.g., corrupted configuration or safety-critical invariant violated).

- `[R]`:
  - Error propagation must preserve enough context for downstream processing and audit.

- `[S]`:
  - Critical control paths should avoid long error chains; prefer:
    - Local checks.
    - Well-defined safe fallback states.
    - Explicit system transitions to **safe states** on unrecoverable errors.
