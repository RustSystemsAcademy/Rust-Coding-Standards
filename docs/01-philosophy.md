<!-- ./docs/01-philosophy.md -->
# Philosophy & Scope

## Goals

Our Rust coding standards exist to:

- Encourage **consistency** across all Rust codebases.
- Favor **clarity over cleverness**.
- Minimize **undefined or surprising behavior**.
- Make it easy to onboard new engineers to existing projects.

These standards apply to:

- All production Rust crates.
- Internal tooling in Rust.
- Example code in documentation and training material (unless explicitly simplified).

## Principles

1. **Prefer clarity to brevity**  
   Code should be obvious to a competent Rust developer without deep context.

2. **Leverage the compiler**  
   Use types, lifetimes, and the borrow checker to encode invariants.

3. **Local reasoning**  
   Prefer designs where the behavior of a module/function can be reasoned about locally.

4. **Safe by default**  
   - Prefer safe Rust.  
   - `unsafe` is allowed only when justified and documented (see [Unsafe Code & Security](10-unsafe-and-security.md)).

5. **Automation over hand-checking**  
   - Use `rustfmt` and Clippy.  
   - Enforce standards in CI, not via memory and manual review.

## Non-Goals

- This guide is not a Rust tutorial.
- This guide does not replace official Rust documentation.
- This guide does not dictate project management or branching strategies.
