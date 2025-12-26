<!-- ./docs/08-concurrency-and-async.md -->
# Concurrency and Async

Concurrency can introduce subtle bugs. This section standardizes concurrency and async patterns.

## 8.1 Concurrency Principles

- Prefer **message passing** over shared mutable state.
- Keep concurrency decisions centralized and explicit.
- Avoid “clever” lock-free code unless it is absolutely necessary and well-reviewed.

## 8.2 Threading Model

- Specify per project:
  - Whether you use `std::thread`, an async runtime (e.g., Tokio), or a mix.
  - How many threads are expected in steady state.

- `[G]`:
  - It is acceptable to mix blocking and async as long as it is documented and does not deadlock.
- `[R][S]`:
  - Avoid blocking operations in async contexts unless they are isolated to dedicated blocking pools.
  - Document the threading model in the architecture/design doc.

## 8.3 Shared State and Synchronization

- Default to **immutable data** where possible (e.g., cloning `Arc` wrapping immutable types).
- When shared mutable state is needed:
  - Prefer `Arc<Mutex<T>>` or `Arc<RwLock<T>>` over lower-level primitives.
  - Keep lock scopes small and clearly delimited.

- **Rules**
  - Avoid holding locks across:
    - `await` points.
    - Long-running operations or I/O.
  - Document invariants in comments:
    - Who owns state.
    - Which thread/task is allowed to mutate it.
    - In what order locks may be taken (to avoid deadlocks).

- `[S]`:
  - Forbid ad-hoc lock ordering; define and document a **global lock acquisition order** for shared resources.
  - Strongly discourage implementing your own synchronization primitives.
  - If you must, require:
    - Design documentation.
    - Peer review from experienced concurrency engineers.
    - Targeted tests (including stress tests).

## 8.4 Async Guidelines

- Clearly separate async and sync boundaries:
  - Provide sync facades only where necessary.
  - Avoid blocking in async code (use `spawn_blocking` or equivalent).

- Error handling in async tasks:
  - **Never** silently drop `JoinHandle` errors.
  - Log or propagate errors from tasks.

- `[R]`:
  - Critical financial operations must not depend on “fire-and-forget” tasks without monitoring:
    - Use structured task management (e.g., task supervisors, cancellation tokens).
- `[S]`:
  - Safety-critical actions must avoid complex async dependency chains that are hard to reason about.
  - Prefer simpler, deterministic scheduling where possible.

## 8.5 Send / Sync Expectations

- Types that are shared across threads must be:
  - `Send` and, if shared, `Sync`.
- Be explicit about what is safe to share:
  - Use `#[deny(clippy::non_send_fields_in_send_ty)]` or similar lints.
- `[S]`:
  - Forbid `unsafe impl Send` or `unsafe impl Sync` unless:
    - Justified in detailed comments.
    - Reviewed by someone experienced with Rust’s memory model.
