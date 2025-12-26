<!-- ./docs/04-modules-and-organization.md -->
# Modules & Project Organization

## Crate Layout

Prefer a clear, layered structure:

```text
src/
├── main.rs          # binary entry point (if applicable)
├── lib.rs           # crate root, re-exports core modules
├── config.rs
├── domain/
│   ├── mod.rs
│   ├── model.rs
│   └── service.rs
├── infrastructure/
│   ├── mod.rs
│   ├── http.rs
│   ├── db.rs
│   └── telemetry.rs
└── util.rs
```
- `lib.rs` should define the public API surface.  
- Avoid deeply nested module hierarchies unless clearly justified.  

## Re-Exports  

- Re-export frequently used types at the crate root (`lib.rs`) when it improves ergonomics.  
- Avoid gratuitous re-exports that obscure where types come from.  

## Visibility  

- Prefer the most restrictive visibility that works:  
  - `pub(crate)` over `pub` when limited to the crate.  
  - `pub(super)` within module hierarchies.

Document any intentionally public API surface.  
