<!-- ./docs/02-formatting-and-style.md -->
# Formatting & Style

## Source of Truth

- All formatting is handled by `rustfmt`.
- Projects **must not** hand-format code in ways that fight `rustfmt`.

A shared `rustfmt.toml` lives at the root of each project, ideally derived from
this repository.

## Line Length

- Target line width: **100** (or 80, if you prefer; pick one and enforce it here).
- Do not manually break lines in ways that fight `rustfmt`.

Example `rustfmt.toml`:

```toml
max_width = 100
edition = "2021"
use_small_heuristics = "Max"
```

## Import

- Group standard library, third-party, and crate-local imports:  

```rust
use std::collections::HashMap;

use anyhow::Result;
use tokio::task::JoinHandle;

use crate::config::AppConfig;
use crate::service::MyService;
```
- Always prefer explicit imports over glob imports (`use crate::foo::*;`), except in clear patterns like prelude modules.

## Braces and Control Flow

- Always use braces, even for single-line `if` / `else` / `match` arms with side effects:

```rust
if condition {
    do_something();
} else {
    do_something_else();
}
```

## Trailing Commas

- Allow trailing commas in multi-line lists, structs, and function calls:  

```rust
let config = Config {
    host: "localhost".into(),
    port: 8080,
};
```

This reduces diff noise and is the default rustfmt behavior.  

## Whitespace and Blank Lines

- Use blank lines to separate logical blocks:  
  - Between function definitions  
  - Between impl blocks   
  - Between top-level items  

Avoid multiple consecutive blank lines.  
