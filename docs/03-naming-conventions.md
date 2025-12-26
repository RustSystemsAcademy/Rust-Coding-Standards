<!-- ./docs/03-naming-conventions.md -->
# Naming Conventions

## General Rules

- **Crates**: `kebab-case` (e.g., `my-service-core`, `telemetry-worker`).
- **Modules & files**: `snake_case` (e.g., `config_loader.rs`).
- **Types (structs, enums, traits)**: `UpperCamelCase` (e.g., `AppConfig`, `TelemetryEvent`).
- **Functions & methods**: `snake_case` (e.g., `start_worker`, `load_config`).
- **Constants & statics**: `SCREAMING_SNAKE_CASE`.
- **Generic type parameters**: short `UpperCamelCase` (e.g., `T`, `K`, `V`, `Item`).

## Semantics

- Functions should be named with **verbs**: `load_config`, `start_server`, `spawn_worker`.
- Types should be **nouns**: `Config`, `Server`, `WorkerPool`.
- Boolean-returning functions should:
  - Either be predicates starting with `is_`, `has_`, `can_`, etc.
  - Or return `Result<()>` for operations that can fail.

## Acronyms

- Treat acronyms as words: `HttpClient`, `TlsConfig` (not `HTTPClient`).

## Error Types

- Application-wide error enum: `AppError`, `ServiceError`, etc.
- Specific domain errors: `ConfigError`, `ParseError`, etc.

See [Error Handling](05-error-handling.md) for details.
