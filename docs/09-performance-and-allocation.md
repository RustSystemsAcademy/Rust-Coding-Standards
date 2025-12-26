<!-- ./docs/09-performance-and-allocation.md -->
# Performance and Allocation

Performance is a design concern, not an afterthought. However, premature optimization is still a risk.

## 9.1 When to Optimize

- Start with **clear, correct code**.
- Measure before optimizing:
  - Use benchmarks (e.g., `criterion`) for hot paths.
  - Use profiler tools appropriate to your environment.

- `[R]`:
  - Document performance SLOs for important operations (e.g., typical and max latency).
- `[S]`:
  - Document worst-case execution time (WCET) assumptions and how they are enforced/measured.

## 9.2 Avoiding Unnecessary Allocations and Cloning

- Prefer borrowing (`&T`) over owning (`T`) where lifetimes allow.
- Avoid unnecessary `clone()` calls, especially in tight loops and hot paths.
- Reserve collections when size is known or bounded (e.g., `Vec::with_capacity`).

- `[R]`:
  - For high-throughput trading or risk systems, treat allocations in hot paths as suspect:
    - Pre-allocate where possible.
    - Use object pools only when clearly beneficial and safe.
- `[S]`:
  - Avoid unbounded dynamic allocations in safety-critical control loops:
    - Pre-allocate buffers.
    - Avoid patterns that can cause unbounded growth or fragmentation.

## 9.3 Latency and Throughput

- Define latency goals:
  - Typical (`P50`, `P95`) and tail (`P99`, `P99.9`) targets for key operations.
- Define throughput goals:
  - Expected requests per second, messages per second, etc.

- `[R]`:
  - Performance regressions in critical financial flows must be detected:
    - Baseline benchmarks checked in CI (or regularly).
- `[S]`:
  - Safety-critical loops should have clear timing budgets and deterministic behavior.
  - Avoid non-deterministic latency sources:
    - Unbounded blocking operations.
    - Unbounded queue lengths.

## 9.4 Allocation in Async and Concurrency

- Avoid allocation-heavy patterns within tight async loops.
- Be aware of:
  - Task scheduling overhead.
  - Mutex contention and its impact on latency.

- `[R][S]`:
  - For hot paths:
    - Prefer fixed-size structures where possible.
    - Explicitly evaluate the trade-offs of using `Arc` and locking.

## 9.5 Profiling Guidelines

- For performance work, always record:
  - The scenario measured.
  - Hardware and environment.
  - Before/after metrics.

- Tools (examples):
  - `criterion` for micro-benchmarks.
  - OS or language profilers for CPU/time (e.g., `perf` on Linux).

Documentation of performance assumptions is essential for `[R][S]` systems.
