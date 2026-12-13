---
name: embedded-library-builder
description: Procedural skill for building the meilisearch-lib crate - an embedded Rust API for Meilisearch
version: 1.0.0
author: claude-code
created: 2026-01-30
tags:
  - rust
  - library-design
  - meilisearch
  - embedded
  - api-design
---

# Embedded Library Builder

> "From iron ore to tempered steel—one ingot at a time."

A procedural skill encoding HOW to build the `meilisearch-lib` crate—not just reference material, but a step-by-step process for creating an ergonomic embedded Rust library.

---

## When to Use This Skill

Use this skill when:
- Implementing `meilisearch-lib` crate components
- Designing public API types and methods
- Wrapping IndexScheduler operations
- Implementing chat completions with hybrid search
- Adding search functionality
- Creating builder patterns and configuration
- Writing library documentation

## When NOT to Use This Skill

Do not use this skill for:
- HTTP server development (use existing routes patterns)
- Meilisearch binary crate work
- Frontend/UI changes
- Anthropic/OpenAI integration in HTTP layer (use meilisearch-anthropic-integrator)
- Database schema changes

---

## Core Procedure

### Phase 1: Preparation

1. **Load context**
   ```
   Read: ./Tasks.md (current work items)
   Read: ./constitution.md (inviolable rules)
   Read: ./CHECKLIST.md (progress tracking)
   Read: ./Design.md (architecture reference)
   ```

2. **Verify environment**
   ```bash
   cargo build -p index-scheduler  # Confirms dependency builds
   ```

3. **Identify current task** from Tasks.md

### Phase 2: Implement

1. **Read before writing**
   - Study `Design.md` for the component's specification
   - Find similar patterns in existing crates
   - Understand IndexScheduler API

2. **Implement with ergonomics in mind**
   - Use `impl Into<T>` for flexible parameters
   - Use builder pattern for configuration
   - No internal types in public API
   - All errors via Result

3. **Add documentation immediately**
   - Doc comments on all public items
   - `# Examples` section with working code
   - `# Errors` section where relevant

### Phase 3: Verify (VIGIL)

This phase is **constitutional**—NEVER skip.

```bash
cargo build -p meilisearch-lib           # Must pass
cargo clippy -p meilisearch-lib -- -D warnings  # Must pass
cargo test -p meilisearch-lib            # Must pass
cargo doc -p meilisearch-lib --no-deps   # Must pass
```

**Task is NOT complete until all four pass.**

### Phase 4: Update Tracking

1. Mark task complete in `./Tasks.md`
2. Update `./CHECKLIST.md`
3. Document any patterns learned

---

## Key Patterns (Load on Demand)

### Builder Pattern for Configuration

```rust
pub struct Config {
    db_path: PathBuf,
    max_index_size: usize,
    max_task_db_size: usize,
}

impl Config {
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::default()
    }
}

pub struct ConfigBuilder {
    db_path: Option<PathBuf>,
    max_index_size: Option<usize>,
    max_task_db_size: Option<usize>,
}

impl ConfigBuilder {
    pub fn db_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.db_path = Some(path.into());
        self
    }

    pub fn build(self) -> Result<Config, Error> {
        let db_path = self.db_path.ok_or(Error::MissingDbPath)?;
        Ok(Config {
            db_path,
            max_index_size: self.max_index_size.unwrap_or(100 * 1024 * 1024 * 1024),
            max_task_db_size: self.max_task_db_size.unwrap_or(10 * 1024 * 1024 * 1024),
        })
    }
}
```

### Wrapper Types (Never Expose Internals)

```rust
// WRONG: Exposes index_scheduler types
pub fn get_task(&self, id: u32) -> Result<index_scheduler::Task, Error>;

// RIGHT: Wrapper type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskView {
    pub uid: u32,
    pub status: TaskStatus,
    pub kind: TaskKind,
    // ...
}

pub fn get_task(&self, id: u32) -> Result<TaskView, Error>;
```

### Ergonomic Parameters

```rust
// WRONG: Requires exact String
pub fn create_index(&self, uid: String) -> Result<TaskView, Error>;

// RIGHT: Accepts anything that can become String
pub fn create_index(&self, uid: impl Into<String>) -> Result<TaskView, Error>;

// WRONG: Requires Option wrapping
pub fn create_index(&self, uid: String, primary_key: Option<String>) -> Result<TaskView, Error>;

// RIGHT: Optional parameter with impl Into
pub fn create_index(
    &self,
    uid: impl Into<String>,
    primary_key: Option<impl Into<String>>,
) -> Result<TaskView, Error>;
```

### Streaming with futures::Stream (DD-002)

```rust
use futures::Stream;

pub fn chat_completion_stream(
    &self,
    request: ChatRequest,
) -> Result<impl Stream<Item = Result<ChatChunk, Error>> + Send, Error>
```

---

## Design Decisions Reference

| Decision | Summary |
|----------|---------|
| DD-001 | ChatConfig integrated into MeilisearchLib; reuse existing provider modules |
| DD-002 | Public API uses `futures::Stream`; internal uses `tokio::sync::mpsc` |
| DD-003 | Reuse existing `routes/chats/` modules via dependency, no code duplication |
| DD-004 | JSON format for chat config disk persistence |
| DD-005 | Unified `Error` enum with categorical organization |

---

## Key Files

| File | Purpose |
|------|---------|
| `crates/meilisearch-lib/src/lib.rs` | Public API exports |
| `crates/meilisearch-lib/src/client.rs` | MeilisearchLib struct |
| `crates/meilisearch-lib/src/config.rs` | Configuration builder |
| `crates/meilisearch-lib/src/error.rs` | Error types |
| `crates/meilisearch-lib/src/indexes/` | Index, document, search, settings |
| `crates/meilisearch-lib/src/tasks.rs` | Task operations |
| `crates/meilisearch-lib/src/chat/` | Chat config and completions |

---

## Common Pitfalls

| Pitfall | Symptom | Fix |
|---------|---------|-----|
| Exposing IndexScheduler types | Compile error when scheduler changes | Use wrapper types |
| Using `unwrap()` | Panic in user code | Always use `?` or proper error handling |
| Blocking in async | Runtime hangs | Use `tokio::fs`, not `std::fs` |
| Missing docs | `cargo doc` warnings | Add doc comments to all public items |
| Complex generic bounds | Confusing API | Prefer `impl Trait` in parameters |

---

## Integration Points

This skill integrates with:
- **constitution.md** — Inviolable rules checked before every action
- **Tasks.md** — Work items and dependency graph
- **CHECKLIST.md** — Progress tracking
- **Design.md** — Full technical architecture
- **AGENT.md** — Agent personality and modes

---

## Error Handling

| Situation | Response |
|-----------|----------|
| VIGIL fails | Fix before proceeding—task is NOT complete |
| Type mismatch | Read actual type definition from scheduler/milli |
| Unknown IndexScheduler API | Search codebase for examples |
| Blocked by dependency | Surface blocker clearly, consider T-010a approach |

**Exit codes for verification:**
```
0 = All checks pass (proceed)
1 = Build failed
2 = Clippy failed (warnings are failures)
3 = Tests failed
4 = Doc generation failed
```

---

## Resources

| Resource | Content |
|----------|---------|
| `./Design.md` | Full technical architecture, code sketches |
| `./Tasks.md` | Implementation work items |
| `./Requirements.md` | EARS-format requirements, design decisions |
| `./constitution.md` | Inviolable rules |
| `crates/index-scheduler/` | Core scheduler implementation |
| `crates/milli/` | Search engine core |
| `crates/meilisearch/src/routes/chats/` | Existing chat implementation patterns |
