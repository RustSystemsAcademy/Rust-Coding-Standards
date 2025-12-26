# Assurance Profiles (General, Regulated, Safety-Critical)

This section defines **assurance profiles** that extend the base Rust coding standards for
projects with higher regulatory or safety requirements.

The profiles are:

- **[G] General Production**  
  - Default for most internal tools and services.
- **[R] Regulated / Financial**  
  - Systems in banking, trading, payments, or other regulated financial domains.
- **[S] Safety-Critical**  
  - Systems whose failure can cause harm to people, property, or the environment.

> Each rule in this guide may be annotated with `[G]`, `[R]`, `[S]` to indicate which
> profiles it applies to.  
> - If no annotation is present, assume `[G][R][S]` (applies to all).
> - Stricter profiles **inherit** all requirements from less strict ones:
>   - `[S]` ⊇ `[R]` ⊇ `[G]`.

## Mapping Systems to Profiles

Use this table to classify a project:

| Profile | Description | Example Systems |
|--------|-------------|-----------------|
| [G] General | Standard production systems without strong regulatory or safety requirements. | Internal tools, dashboards, non-critical microservices. |
| [R] Regulated / Financial | Systems in regulated financial environments, especially where auditability, security, and resilience are mandated. | Payment processing, trading gateways, risk calculation services, KYC/AML pipelines. |
| [S] Safety-Critical | Systems where failures can injure people, damage equipment, or violate safety standards. | Avionics components, automotive control code, industrial controllers, medical devices. |

If you are unsure whether a system is `[R]` or `[S]`, assume the **more strict** profile.

## Profile-Specific Expectations

### [G] General Production

- Follow all **base** coding standards (formatting, naming, modules, etc.).
- Aim for:
  - Reasonable test coverage.
  - No obvious panics in hot paths.
  - Basic observability (logs and metrics).

### [R] Regulated / Financial (extends [G])

Additional expectations for financial/regulated systems:

- **SDLC & Process**
  - Documented SDLC (requirements → design → implementation → test).
  - Change management via pull requests with mandatory review.
  - Environment separation (dev / test / staging / prod).

- **Security**
  - Threat modeling for critical flows (e.g., payments, orders).
  - Strong authN/authZ patterns (least privilege, role-based access).
  - Encryption in transit and at rest for sensitive data.

- **Code-Level Rules**
  - Stricter error handling (no silent failures; all errors either logged or propagated).
  - Strong domain types for sensitive data (e.g., card numbers, account IDs).
  - Immutable, tamper-evident logging for business events and security events.

### [S] Safety-Critical (extends [R])

Additional expectations for safety-critical systems:

- **Traceability**
  - Requirements → design → code → tests are traceable (IDs in docs, commits, tests).
  - Safety requirements and hazard mitigations clearly documented.

- **Language Subset & Unsafe**
  - Constrained Rust subset:
    - Very limited `unsafe` usage; centralized and justified.
    - Strongly discouraged panics in all operational code paths.
  - Prefer total functions (well-defined behavior for all valid inputs).

- **Verification**
  - High and justified code coverage targets.
  - Use of static analysis and (optional) formal tools on critical components.
  - Documented verification plan for each safety requirement.

## How to Use Profiles in This Repository

- When starting a new project:
  1. Classify it as `[G]`, `[R]`, or `[S]`.
  2. Adopt all rules tagged for that profile and below.
  3. Record the chosen profile in the project’s `README.md` or architecture doc.

- When reading other sections:
  - Look for annotations like:
    - “**Rule:** Avoid `unwrap()` in production code. `[R][S]`”
    - “**Rule:** No panics in safety-critical control loops. `[S]`”

This allows a single set of standards to serve both general-purpose Rust code and
high-assurance domains without forcing all projects to meet the most stringent requirements.
