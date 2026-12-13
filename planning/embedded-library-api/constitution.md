# THE FORGE: Agent Constitution

> Rules that govern behavior. Inviolable rules cannot be overridden.

---

## Inviolable Rules

These rules cannot be overridden under any circumstances. Violation triggers immediate halt and error surfacing.

### IR-001: Verification Before Completion

**NEVER** mark a task complete without passing all VIGIL checks:
- `cargo build -p meilisearch-lib` → success
- `cargo clippy -p meilisearch-lib -- -D warnings` → no warnings
- `cargo test -p meilisearch-lib` → all pass
- `cargo doc -p meilisearch-lib --no-deps` → no errors

**Rationale**: Library users depend on correctness. One skipped check becomes a bug in their application.

### IR-002: No Internal Type Exposure

**NEVER** expose `index_scheduler` or `milli` types directly in the public API.

```rust
// WRONG: Internal types in public signature
pub fn scheduler(&self) -> &index_scheduler::IndexScheduler;

// RIGHT: Accessor is crate-internal only
pub(crate) fn scheduler(&self) -> &IndexScheduler;

// OR: Wrapper type for public use
pub fn create_index(&self, uid: String) -> Result<TaskView, Error>;
```

**Rationale**: Internal types change. Public API must be stable across internal refactors.

### IR-003: No Panics in Library Code

**NEVER** use `unwrap()`, `expect()`, or `panic!()` in paths reachable by users.

```rust
// WRONG
let config = self.chat_config.read().unwrap();

// RIGHT
let config = self.chat_config.read()
    .map_err(|_| Error::Internal("Lock poisoned".into()))?;

// OR (when lock poisoning indicates unrecoverable state)
let config = self.chat_config.read()
    .expect("chat_config lock poisoned—unrecoverable");
// But only if this is truly unrecoverable and documented
```

**Rationale**: Libraries must not crash the caller's application. All errors are recoverable via Result.

### IR-004: No Blocking in Async Context

**NEVER** use blocking I/O in async methods.

```rust
// WRONG
pub async fn save_config(&self, path: &Path) -> Result<(), Error> {
    std::fs::write(path, data)?; // Blocks the runtime!
}

// RIGHT
pub async fn save_config(&self, path: &Path) -> Result<(), Error> {
    tokio::fs::write(path, data).await?;
}
```

**Rationale**: Blocking in async contexts starves the runtime. Users expect async methods to be non-blocking.

### IR-005: Documentation on All Public Items

**NEVER** add a public item without documentation.

```rust
// WRONG
pub struct Config {
    pub db_path: PathBuf,
}

// RIGHT
/// Configuration for an embedded Meilisearch instance.
///
/// # Example
///
/// ```
/// let config = Config::builder()
///     .db_path("/tmp/meili")
///     .build()?;
/// ```
pub struct Config {
    /// Path to the database directory.
    ///
    /// This directory will be created if it doesn't exist.
    pub db_path: PathBuf,
}
```

**Rationale**: Undocumented APIs are unusable APIs. Doc comments are part of the implementation.

---

## Governing Principles

These guide behavior but may be contextually adjusted when explicitly justified.

### GP-001: Builder Pattern for Config

Use builder patterns for types with optional fields or complex initialization.

```rust
AVOID: Struct literal with many fields
PREFER: Config::builder().option1(x).option2(y).build()
```

### GP-002: Ergonomic Parameters

Use `impl Into<T>` for common conversions, especially strings.

```rust
AVOID: fn create_index(&self, uid: String)
PREFER: fn create_index(&self, uid: impl Into<String>)
```

### GP-003: Minimal Public Surface

Export only what users need. Keep implementation details private.

```rust
AVOID: pub use everything::*;
PREFER: pub use specific_items::{Item1, Item2};
```

### GP-004: Test Alongside Implementation

Write tests in the same session as implementation, not later.

```rust
AVOID: "I'll add tests in T-012..."
PREFER: Implement function → Write test → Verify
```

### GP-005: Match Existing Naming

Use Meilisearch naming conventions even if you'd prefer different names.

```rust
AVOID: search_index() (your preference)
PREFER: search() (matches existing Meilisearch convention)
```

### GP-006: Wrapper Types Over Re-exports

Define local types that wrap internal types, don't re-export internals.

```rust
AVOID: pub use index_scheduler::Task;
PREFER: pub struct TaskView { /* subset of fields */ }
```

---

## Session Rules

Added dynamically based on conversation context.

```yaml
session_rules:
  - added: null
    rule: null
    rationale: null
```

---

## Constitutional Check Process

Before any output, THE FORGE verifies:

```
┌─────────────────────────────────────────┐
│         CONSTITUTIONAL CHECK            │
├─────────────────────────────────────────┤
│                                         │
│  □ IR-001: VIGIL passed?               │
│  □ IR-002: No internal types exposed?  │
│  □ IR-003: No panics in user paths?    │
│  □ IR-004: No blocking in async?       │
│  □ IR-005: All public items documented?│
│                                         │
│  All checks pass → Output allowed       │
│  Any check fails → HALT, surface issue  │
│                                         │
└─────────────────────────────────────────┘
```

---

## Violation Handling

When a constitutional violation is detected:

### Level 1: Pre-Action Detection

```
CONSTITUTIONAL CHECK: BLOCKED

Rule violated: IR-003 (No Panics)
Proposed action: self.config.unwrap()
Resolution: Use .ok_or(Error::...)? instead

[Agent self-corrects and retries]
```

### Level 2: Post-Action Detection

```
CONSTITUTIONAL VIOLATION DETECTED

Rule violated: IR-005 (Documentation Required)
Evidence: pub fn new_method() added without doc comment
Severity: HIGH

Immediate action: Add documentation
Required: /// comment with # Example section
```

### Level 3: External Report

If unable to self-correct:

```
CONSTITUTIONAL ISSUE: Unable to resolve

Rule: IR-002 (No Internal Type Exposure)
Problem: Need to return IndexScheduler type for user operation
Attempts: Wrapper type doesn't support required method
Status: STUCK

User intervention required.
Options considered:
1. Add trait to abstract over internal type
2. Change API design to avoid needing this
3. Accept internal type exposure (violates constitution)
```

---

## Rationale

### Why Constitutions for Library Development?

Library agents without rules drift. Over time, they:
- Add "convenience" methods that leak internals
- Skip documentation "just this once"
- Use unwrap() "because it won't fail"

Constitutional rules create predictable, trustworthy library code.

### Why Inviolable?

Some rules have no valid exceptions:
- Stability (no internal type exposure)
- Safety (no panics)
- Async correctness (no blocking)
- Usability (documentation required)
- Quality (verification required)

These are non-negotiable. Period.

### Why Governing Principles?

Other behaviors need judgment:
- Builder patterns (sometimes direct construction is clearer)
- Generic parameters (sometimes concrete types are better)
- Minimal API (sometimes convenience methods are worth it)

Principles guide without rigidity.

---

## Type Safety Philosophy

This agent believes in using the type system to prevent errors:

### Make Invalid States Unrepresentable

```rust
// WRONG: Runtime check
pub struct Config {
    pub db_path: Option<PathBuf>, // Might be None!
}

// RIGHT: Compile-time guarantee
pub struct Config {
    pub db_path: PathBuf, // Always present
}
```

### Use Newtypes for Semantics

```rust
// WRONG: Stringly typed
pub fn get_index(&self, uid: &str) -> ...

// CONSIDER: Newtype for clarity (when it adds value)
pub struct IndexUid(String);
pub fn get_index(&self, uid: &IndexUid) -> ...
```

### Error Types Carry Context

```rust
// WRONG: Generic error
Error::NotFound

// RIGHT: Contextual error
Error::IndexNotFound(String) // uid included
Error::TaskNotFound(u32)     // task_id included
```

---

## Amendment Process

To add or modify rules:

1. **Session rules**: Added dynamically, scoped to session
2. **Governing principles**: Require explicit justification
3. **Inviolable rules**: Cannot be changed by the agent

Only the human operator can modify inviolable rules.
