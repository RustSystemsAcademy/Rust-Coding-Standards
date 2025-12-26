<!-- ./docs/10-unsafe-and-security.md -->
# Unsafe and Security

Rust’s `unsafe` unlocks powerful capabilities but must be heavily constrained, especially in regulated and safety-critical systems.

## 10.1 Principles

- Prefer safe Rust by default.
- Any `unsafe` must be:
  - **Isolated** (in as few places as possible).
  - **Documented** (invariants and safety contracts).
  - **Reviewed** (by someone who understands Rust’s safety model).

## 10.2 Where `unsafe` Is Allowed

Typical legitimate uses:

- FFI bindings to C/C++ or system APIs.
- Performance-critical operations that cannot be expressed efficiently in safe Rust.
- Low-level abstractions (e.g., lock-free data structures, custom allocators).

- `[G]`:
  - Allow `unsafe` in low-level modules with proper documentation and tests.
- `[R][S]`:
  - **Rule:** Centralize `unsafe` into dedicated crates or modules:
    - E.g., `crate::ffi`, `crate::platform`, `crate::unsafe_utils`.
  - Business logic and domain code must remain in **safe Rust**.

## 10.3 Documentation Requirements for `unsafe`

Every `unsafe` block must include:

- A comment explaining:
  - What safety properties are assumed.
  - Why these properties hold.
  - How a future maintainer can avoid breaking them.

Example:

```rust
// SAFETY: `ptr` was obtained from `Vec::as_mut_ptr()` and `len`
// is guaranteed to be less than or equal to the vector's capacity.
// No other mutable references exist to this memory region.
unsafe {
    do_something_with_raw_parts(ptr, len);
}
```
* `[S]`:
  * Each `unsafe` block must have:
    * An associated design note or reference.
    * A test strategy to validate the assumptions (unit tests, property tests, or static analysis).

## 10.4 Auditing and Review Requirements
* All `unsafe` code must:
  * Be reviewed by at least one engineer experienced in Rust safety.
  * Be included in periodic security/safety reviews.

* `[R]`:
  * Security review of `unsafe` code is mandatory in systems handling sensitive financial data.
* `[S]`:
  * `unsafe` usage must be part of the safety case:
    * Traceable to requirements.
    * Justified, with alternatives considered.

## 10.5 Security Practices
Regardless of `unsafe`, security expectations apply to all code:
* Input handling:
  * Treat all external input as untrusted.
  * Validate and sanitize input early.
* Cryptography:
  * Use well-reviewed libraries.
  * Do not implement cryptographic primitives from scratch.
* Secrets management:
  * Never hard-code credentials, keys, or secrets.
  * Use environment variables, secret stores, or equivalent secure mechanisms.
* `[R]`:
  * Follow secure SDLC practices:
    * Threat modeling.
    * Regular dependency scanning (cargo audit).
    * Patch management for vulnerable crates.
* `[S]`:
  * Consider defense-in-depth:
    * Process isolation.
    * Memory safety plus other mitigations (sandboxing, privilege separation).

## 10.6 Banning Dangerous Patterns
* Ban or heavily lint the following in production code:
  * `mem::uninitialized` (deprecated; UB).
  * `transmute` without very clear justification.
  * Manual lifetime fiddling that bypasses the borrow checker.
* `[R][S]`:
  * Use Clippy and/or custom lint configurations to:
    * Deny known-dangerous APIs.
    * Warn on suspicious patterns in `unsafe`-heavy code.
