# Embedded Library API - Implementation Tasks

## Document Information

| Field | Value |
|-------|-------|
| Feature | Embedded Library API (Direct Crate Interface) |
| Version | 0.3.0 |
| Status | Ready for Implementation |
| Author | Claude Code |
| Created | 2026-01-30 |
| Updated | 2026-01-30 |
| Implements | Design.md v0.2.0 |
| Traces To | Requirements.md v0.2.0 |
| Design Decisions | DD-001 through DD-004 (resolved) |

## Overview

This document defines the implementation tasks for creating the `meilisearch-lib` crate that provides a direct Rust API to Meilisearch without HTTP, with a focus on the specific endpoints used by the target application.

## Phase 1: Foundation (Crate Setup & Core Types)

### T-001: Create Crate Skeleton

**Priority**: P0
**Estimated Effort**: Small
**Traces To**: DC-001, DC-004
**Files**: `crates/meilisearch-lib/`

**Description**:
Create the new crate with proper structure and dependencies.

**Subtasks**:
1. Create `crates/meilisearch-lib/Cargo.toml`
2. Create directory structure (`src/`, `tests/`)
3. Add crate to workspace `Cargo.toml`
4. Create placeholder `src/lib.rs`
5. Verify `cargo build -p meilisearch-lib` succeeds

**Acceptance Criteria**:
- [ ] Crate compiles with `cargo build -p meilisearch-lib`
- [ ] Crate is listed in workspace
- [ ] Dependencies resolve correctly
- [ ] `cargo doc -p meilisearch-lib` generates docs

---

### T-002: Implement Configuration

**Priority**: P0
**Estimated Effort**: Small
**Traces To**: FR-INST-001, FR-INST-002
**Files**: `src/config.rs`
**Depends On**: T-001

**Description**:
Implement `Config` struct and builder for instance configuration.

**Subtasks**:
1. Define `Config` struct with all fields
2. Implement `ConfigBuilder` with fluent API
3. Add validation in `build()` method
4. Implement `to_scheduler_options()` conversion

**Acceptance Criteria**:
- [ ] Builder pattern works: `Config::builder().db_path(...).build()`
- [ ] Missing db_path returns error
- [ ] Defaults applied for optional fields
- [ ] `to_scheduler_options()` produces valid options
- [ ] Unit test: `test_config_builder`

---

### T-003: Implement Error Types

**Priority**: P0
**Estimated Effort**: Small
**Traces To**: NFR-API-002
**Design Decision**: DD-004 (Single Unified Error Enum)
**Files**: `src/error.rs`
**Depends On**: T-001

**Description**:
Define a single unified `Error` enum with HTTP code mapping. Following DD-004, use one enum for all library errors with chat-specific variants as needed, consistent with the `MeilisearchHttpError` pattern in the main crate.

**Subtasks**:
1. Define `Error` enum with variants for: Config, IndexNotFound, DocumentNotFound, TaskNotFound, Search, Chat, ChatNotConfigured, plus `#[from]` conversions
2. Implement `thiserror` derives with descriptive error messages
3. Implement `code()` → `meilisearch_types::error::Code` mapping
4. Implement `status_code()` → `u16` for HTTP compatibility
5. Implement `From` conversions for underlying errors (index_scheduler::Error, milli::Error, io::Error, serde_json::Error)

**Acceptance Criteria**:
- [ ] All error variants defined per DD-004
- [ ] Error messages are descriptive and actionable
- [ ] `code()` returns correct `meilisearch_types::error::Code`
- [ ] `status_code()` returns correct HTTP status (404 for NotFound, 400 for Config, 500 for internal)
- [ ] `#[from]` conversions work for underlying error types
- [ ] Unit test: `test_error_code_mapping`

---

### T-004: Implement MeilisearchLib Core

**Priority**: P0
**Estimated Effort**: Medium
**Traces To**: FR-INST-001, FR-INST-003, FR-SYS-001, FR-SYS-002, NFR-INT-002
**Files**: `src/lib.rs`, `src/client.rs`
**Depends On**: T-002, T-003

**Description**:
Implement the main `MeilisearchLib` struct with initialization, shutdown, and system operations.

**Subtasks**:
1. Define `MeilisearchLib` struct holding `Arc<IndexScheduler>`
2. Implement `MeilisearchLib::new(config)` constructor
3. Map config to `IndexScheduler::new()` options
4. Implement `scheduler()` accessor
5. Implement `shutdown()` method
6. Implement `health()` - always available
7. Implement `set_features(features)` / `get_features()`
8. Ensure `Send + Sync` (add bounds/assertions)

**Acceptance Criteria**:
- [ ] `new()` initializes IndexScheduler
- [ ] No HTTP server started
- [ ] `scheduler()` returns reference
- [ ] `shutdown()` completes cleanly
- [ ] `health()` returns available
- [ ] Feature toggles work (vector_store, etc.)
- [ ] Instance is `Send + Sync`
- [ ] Integration test: create and destroy instance

---

## Phase 2: Index & Document Operations

### T-005: Implement Index Operations

**Priority**: P0
**Estimated Effort**: Medium
**Traces To**: FR-IDX-001 through FR-IDX-004
**Files**: `src/indexes/mod.rs`
**Depends On**: T-004

**Description**:
Implement index CRUD operations.

**Subtasks**:
1. Define `IndexView` and `IndexStats` types
2. Implement `create_index(uid, primary_key)`
3. Implement `get_index(uid)`
4. Implement `delete_index(uid)`
5. Implement `index_stats(uid)`

**Acceptance Criteria**:
- [ ] Create index registers task
- [ ] Get index returns `IndexView` or `IndexNotFound`
- [ ] Delete index registers task
- [ ] Stats returns document count and fields
- [ ] Unit tests for each operation
- [ ] Integration test: create → stats → delete

---

### T-006: Implement Document Operations

**Priority**: P0
**Estimated Effort**: Medium
**Traces To**: FR-DOC-001 through FR-DOC-004
**Files**: `src/indexes/documents.rs`
**Depends On**: T-005

**Description**:
Implement document write operations (add and delete variants).

**Subtasks**:
1. Implement `add_documents(uid, docs, primary_key)`
   - Serialize to NDJSON
   - Create content file via scheduler
   - Register `DocumentAdditionOrUpdate` task
2. Implement `delete_document(uid, id)`
3. Implement `delete_documents_batch(uid, ids)`
4. Implement `delete_all_documents(uid)`

**Acceptance Criteria**:
- [ ] Add documents creates content file
- [ ] Add documents registers task
- [ ] Delete single document registers task
- [ ] Delete batch registers task with multiple IDs
- [ ] Delete all registers DocumentClear task
- [ ] Integration test: add → verify via search → delete

---

### T-007: Implement Task Operations

**Priority**: P0
**Estimated Effort**: Small
**Traces To**: FR-TASK-001, FR-TASK-002
**Files**: `src/tasks.rs`
**Depends On**: T-004

**Description**:
Implement task get and wait operations.

**Subtasks**:
1. Define `TaskView` struct and `From<Task>` impl
2. Implement `get_task(id)`
3. Implement `wait_for_task(id, timeout)` with polling

**Acceptance Criteria**:
- [ ] Get task returns `TaskView` or `TaskNotFound`
- [ ] Wait polls until completion
- [ ] Wait respects timeout
- [ ] Unit test: `test_wait_for_task_timeout`
- [ ] Integration test: enqueue → wait → verify

---

## Phase 3: Search & Settings

### T-008: Implement Hybrid Search

**Priority**: P0
**Estimated Effort**: Large
**Traces To**: FR-SEARCH-001
**Files**: `src/indexes/search.rs`
**Depends On**: T-005

**Description**:
Implement hybrid search (keyword + semantic).

**Subtasks**:
1. Define `SearchQuery` struct with hybrid parameters
2. Define `SearchResult` struct
3. Define `HybridQuery` struct
4. Implement `search(uid, query)`
   - Get index from scheduler
   - Build `milli::Search` from query
   - Execute search
   - Format hits with fields
5. Implement `build_search_params()` helper
6. Implement `format_hits()` helper

**Acceptance Criteria**:
- [ ] Basic text search works
- [ ] Hybrid search (keyword + semantic) works
- [ ] Filter parameter works
- [ ] Pagination (offset/limit) works
- [ ] Field selection works
- [ ] Processing time tracked
- [ ] Integration test: index → configure embedder → search

---

### T-009: Implement Settings Operations

**Priority**: P0
**Estimated Effort**: Small
**Traces To**: FR-SET-001, FR-SET-002
**Files**: `src/indexes/settings.rs`
**Depends On**: T-005

**Description**:
Implement settings update and embedder configuration.

**Subtasks**:
1. Re-export `Settings` from `meilisearch_types`
2. Implement `update_settings(uid, settings)`
3. Implement `get_embedders(uid)`
4. Implement `update_embedders(uid, embedders)`

**Acceptance Criteria**:
- [ ] Update settings registers task
- [ ] Get embedders returns current config
- [ ] Update embedders registers task
- [ ] Integration test: configure embedder → verify

---

## Phase 4: Chat Integration

### T-010a: Extract Shared Chat Types (Prerequisite)

**Priority**: P1
**Estimated Effort**: Medium
**Design Decision**: DD-001 (Provider Module Strategy)
**Files**: `crates/meilisearch-types/src/chat/`, `crates/meilisearch/src/routes/chats/`
**Depends On**: None (can be done in parallel with Phase 1-3)

**Description**:
Extract chat provider types from `routes/chats/` into a shared location in `meilisearch-types` so they can be reused by `meilisearch-lib` without code duplication. This is a prerequisite for T-010 and T-011.

**Subtasks**:
1. Create `crates/meilisearch-types/src/chat/mod.rs` module
2. Move/copy core types from `routes/chats/anthropic.rs`:
   - `AnthropicConfig` struct
   - `AnthropicRequest`, `AnthropicResponse`, `AnthropicMessage` types
   - `AnthropicStreamEvent` and related SSE types
   - `AnthropicClientError` enum
3. Move/copy `Config` enum from `routes/chats/config.rs`
4. Move/copy error types from `routes/chats/errors.rs`:
   - `StreamErrorEvent`, `StreamError`
   - Provider error conversions
5. Update `routes/chats/` to import from `meilisearch_types::chat`
6. Make `AnthropicClient` reusable (may need to stay in `meilisearch` crate due to HTTP dependencies)
7. Add `pub mod chat;` to `meilisearch-types/src/lib.rs`

**Acceptance Criteria**:
- [ ] `meilisearch-types` exposes chat types via `meilisearch_types::chat::`
- [ ] Existing `routes/chats/` code compiles using imported types
- [ ] No functionality changes to existing chat completions
- [ ] Types have proper documentation
- [ ] `cargo test -p meilisearch` passes

---

### T-010: Implement Chat Configuration

**Priority**: P1
**Estimated Effort**: Medium
**Traces To**: FR-CHAT-001 through FR-CHAT-003
**Design Decisions**: DD-001 (Provider Module Strategy), DD-003 (JSON Persistence)
**Files**: `src/chat/config.rs`
**Depends On**: T-004, T-010a

**Description**:
Implement in-memory chat configuration with optional JSON disk persistence. Per DD-003, use JSON (not TOML) for config file serialization to maintain consistency with the rest of the Meilisearch API.

**Subtasks**:
1. Define `ChatConfig` struct with all fields:
   - `source`: Provider enum (OpenAI, Anthropic) - reuse `ChatCompletionSource` from `meilisearch_types`
   - `api_key`: String
   - `base_url`: Option<String>
   - `model`: String
   - `system_prompt`: Option<String>
   - `prompts`: Option<PromptTemplates>
2. Add `Arc<RwLock<Option<ChatConfig>>>` to MeilisearchLib
3. Implement `set_chat_config(config)`
4. Implement `get_chat_config()` → `Option<ChatConfig>`
5. Implement `clear_chat_config()`
6. Implement `save_chat_config(path)` → JSON serialization via `serde_json::to_string_pretty()`
7. Implement `load_chat_config(path)` → JSON deserialization via `serde_json::from_str()`

**Acceptance Criteria**:
- [ ] Set config stores in memory
- [ ] Get config returns current or None
- [ ] Clear config removes from memory
- [ ] Save writes pretty-printed JSON to disk
- [ ] Load reads JSON and sets active
- [ ] Thread-safe access (Arc<RwLock>)
- [ ] Config file uses `.json` extension convention
- [ ] Unit tests for lifecycle

---

### T-011: Implement Chat Completions

**Priority**: P1
**Estimated Effort**: Large
**Traces To**: FR-CHAT-004, FR-CHAT-005
**Design Decisions**: DD-001 (Provider Module Strategy), DD-002 (futures::Stream)
**Files**: `src/chat/completions.rs`
**Depends On**: T-008, T-010, T-010a

**Description**:
Implement RAG pipeline for chat completions. Per DD-001, reuse the existing provider modules from `routes/chats/` rather than copying code. Per DD-002, use `futures::Stream` for streaming responses.

**Subtasks**:
1. Define `ChatRequest` struct (can wrap `async_openai::types::CreateChatCompletionRequest`)
2. Define `ChatResponse` struct (can wrap `async_openai::types::CreateChatCompletionResponse`)
3. Define `Message` enum (user/assistant/system/tool) - reuse `async_openai` types where possible
4. Implement `chat_completion(request)`:
   - Get chat config or return `Error::ChatNotConfigured`
   - Extract query from messages
   - Search index with hybrid search
   - Format context from hits
   - Build LLM request (OpenAI format for all providers)
   - Route to appropriate provider client:
     - Anthropic: use `AnthropicClient` from shared module
     - OpenAI/Azure/Mistral/vLLM: use `async_openai::Client` with `Config` enum
   - Return response
5. Implement `chat_completion_stream(request)`:
   - Return `impl Stream<Item = Result<ChatChunk, Error>> + Send` (per DD-002)
   - Handle provider-specific SSE formats via existing stream implementations
   - Anthropic: `AnthropicStream` already implements `futures::Stream`
6. Import provider modules via dependency (per DD-001):
   - `AnthropicClient`, `AnthropicConfig` from shared `meilisearch-types/src/chat/`
   - `Config` enum for OpenAI-compatible providers

**Acceptance Criteria**:
- [ ] Non-streaming completion works
- [ ] Streaming completion returns `impl Stream<Item = Result<ChatChunk, Error>>`
- [ ] OpenAI provider works
- [ ] Anthropic provider works (using existing `AnthropicClient`)
- [ ] Tool calls supported
- [ ] Context from search included
- [ ] Returns `Error::ChatNotConfigured` when config missing
- [ ] No code duplication from `routes/chats/` modules
- [ ] Integration test: configure → index → chat

---

## Phase 5: Polish & Testing

### T-012: Add Unit Tests

**Priority**: P1
**Estimated Effort**: Medium
**Files**: `src/**/*.rs` (inline tests)
**Depends On**: T-001 through T-011

**Description**:
Add unit tests for all modules.

**Test Cases**:
- [ ] `test_config_builder_all_options`
- [ ] `test_config_validation_errors`
- [ ] `test_error_code_mapping_all_variants`
- [ ] `test_index_view_serialization`
- [ ] `test_search_query_defaults`
- [ ] `test_task_view_from_task`
- [ ] `test_chat_config_lifecycle`
- [ ] `test_chat_config_serialization`

---

### T-013: Add Integration Tests

**Priority**: P1
**Estimated Effort**: Large
**Files**: `tests/`
**Depends On**: T-012

**Description**:
Add integration tests for full workflows.

**Test Cases**:
- [ ] `test_full_index_lifecycle` - create → stats → delete
- [ ] `test_document_add_delete` - add → search → delete
- [ ] `test_hybrid_search_workflow` - embedder → index → search
- [ ] `test_task_wait` - enqueue → wait → verify
- [ ] `test_chat_completion_workflow` - config → index → chat
- [ ] `test_concurrent_operations` - multiple threads
- [ ] `test_error_scenarios` - not found, invalid config

---

### T-014: Add Documentation

**Priority**: P2
**Estimated Effort**: Medium
**Files**: `src/lib.rs`, `README.md`
**Depends On**: T-001 through T-011

**Description**:
Add comprehensive documentation.

**Subtasks**:
1. Write module-level docs with examples
2. Document all public types and methods
3. Add `# Examples` sections
4. Add `# Errors` sections where relevant
5. Create `README.md` with quick start
6. Ensure `cargo doc` generates clean output

**Acceptance Criteria**:
- [ ] All public items have doc comments
- [ ] Examples compile (`cargo test --doc`)
- [ ] README has installation and usage
- [ ] No `cargo doc` warnings

---

## Task Dependencies Graph

```
T-001 ──► T-002 ──┐
         T-003 ──┼──► T-004 ──► T-005 ──► T-006
                 │              │         T-008 ──┐
                 │              │         T-009   │
                 │              │                 │
                 │              └──► T-007        │
                 │                                │
                 │    T-010a ──► T-010 ──────────┼──► T-011
                 │       │         │              │
                 │       └─────────┴──────────────┘
                 │
                 └──────────────────────────────────► T-012 ──► T-013
                                                      T-014
```

**Legend**:
- T-010a can run in parallel with Phases 1-3 (independent of meilisearch-lib)
- T-010, T-011 depend on both T-010a (shared types) and T-004 (core lib)
- T-011 requires T-008 (search) and T-010 (chat config)

## Execution Order

**Phase 1** (Foundation):
1. T-001: Create crate skeleton
2. T-002, T-003: Config and errors (parallel)
3. T-004: MeilisearchLib core (with health and features)

**Phase 2** (Core Operations):
4. T-005: Index operations
5. T-006, T-007: Documents and tasks (parallel)

**Phase 3** (Search & Settings):
6. T-008: Hybrid search
7. T-009: Settings and embedders

**Phase 4** (Chat):
8. T-010a: Extract shared chat types (can start earlier, in parallel with Phase 1-3)
9. T-010: Chat configuration (after T-004 and T-010a)
10. T-011: Chat completions (after T-008, T-010, T-010a)

**Phase 5** (Polish):
11. T-012, T-014: Unit tests and docs (parallel)
12. T-013: Integration tests

## Estimated Total Effort

| Phase | Tasks | Effort |
|-------|-------|--------|
| Phase 1 | T-001 to T-004 | ~2-3 days |
| Phase 2 | T-005 to T-007 | ~2-3 days |
| Phase 3 | T-008 to T-009 | ~2-3 days |
| Phase 4 | T-010a, T-010, T-011 | ~4-5 days |
| Phase 5 | T-012 to T-014 | ~2-3 days |
| **Total** | | **~12-17 days** |

**Note**: T-010a (shared type extraction) can be parallelized with earlier phases, potentially reducing calendar time.

## Risk Factors

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| IndexScheduler API incompatibility | Medium | High | Review scheduler API thoroughly before starting |
| Provider API differences | Medium | Medium | Reuse existing Anthropic/OpenAI modules |
| Streaming complexity | Medium | Medium | Study existing SSE implementations |
| Thread safety with chat config | Low | High | Use Arc<RwLock> from the start |

## Design Decisions

### DD-001: Provider Module Strategy - Import via Dependency

**Decision**: Import existing provider modules by making `meilisearch-lib` depend on the `meilisearch` crate's relevant types, rather than copying code.

**Rationale**:
- The existing `routes/chats/anthropic.rs` module (~1900 lines) contains substantial, well-tested code for Anthropic API integration including:
  - Request/response type conversions (OpenAI <-> Anthropic format)
  - Stream state management for tool calls
  - SSE event parsing and transformation
  - Comprehensive error handling with `AnthropicClientError` enum
- The `routes/chats/config.rs` module already provides a `Config` enum wrapping OpenAI/Azure configurations
- Code duplication would create maintenance burden and divergence risk
- The modules are internal (`mod anthropic;` in `routes/chats/mod.rs`) but well-structured

**Implementation**:
1. Extract chat-related types into a shared module (e.g., `meilisearch-types/src/chat/`)
2. Re-export `AnthropicClient`, `AnthropicConfig`, `Config` from a public interface
3. In `meilisearch-lib`, depend on these shared types and the existing client implementations

**Files Affected**:
- `crates/meilisearch-types/src/chat/` (new module)
- `crates/meilisearch/src/routes/chats/anthropic.rs` (minor refactor to use shared types)
- `crates/meilisearch/src/routes/chats/config.rs` (minor refactor)
- `crates/meilisearch-lib/src/chat/` (uses shared types)

---

### DD-002: Streaming Types - Use `futures::Stream`

**Decision**: Use `futures::Stream` trait for streaming responses.

**Rationale**:
- The existing codebase consistently uses `futures::Stream`:
  - `routes/chats/anthropic.rs` line 33: `use futures::Stream;`
  - `routes/chats/chat_completions.rs` line 23: `use futures::StreamExt;`
  - `routes/indexes/documents.rs` line 12: `use futures::StreamExt;`
  - `extractors/payload.rs` line 7: `use futures::Stream;`
  - `external-crates/async-openai/` uses `futures::Stream` throughout
- `tokio_stream` is essentially a re-export of `futures::Stream` with tokio adapters; using `futures::Stream` directly avoids an unnecessary dependency
- The `AnthropicStream` implementation (line 1264) implements `impl Stream for AnthropicStream` directly
- Consistency with existing patterns reduces cognitive load

**Implementation**:
```rust
// In meilisearch-lib/src/chat/completions.rs
use futures::Stream;

pub fn chat_completion_stream(
    &self,
    request: ChatRequest,
) -> Result<impl Stream<Item = Result<ChatChunk, Error>> + Send, Error>
```

---

### DD-003: Config Persistence Format - JSON

**Decision**: Use JSON for chat configuration persistence.

**Rationale**:
- The existing codebase overwhelmingly uses JSON for serialization:
  - All API responses use `serde_json` (`.json()` method calls throughout routes)
  - Document storage and retrieval uses JSON
  - Chat settings are stored/retrieved as JSON via `index_scheduler.chat_settings()`
  - The `ChatCompletionSettings` type in `meilisearch-types` derives `Serialize, Deserialize` for JSON
- TOML is only used for the main server configuration file (`config.toml`) via the `toml` crate
- Chat configs are programmatic data, not human-edited config files - JSON is more appropriate
- JSON has better tooling support for debugging (curl, jq, browser devtools)
- Keeps serialization consistent with the rest of the library API

**Implementation**:
```rust
// In meilisearch-lib/src/chat/config.rs
impl ChatConfig {
    pub fn save_to_file(&self, path: &Path) -> Result<(), Error> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn load_from_file(path: &Path) -> Result<Self, Error> {
        let content = std::fs::read_to_string(path)?;
        let config = serde_json::from_str(&content)?;
        Ok(config)
    }
}
```

---

### DD-004: Error Strategy - Single Unified `Error` Enum

**Decision**: Use a single `Error` enum for all library errors, with chat-specific variants as needed.

**Rationale**:
- The existing `MeilisearchHttpError` in `crates/meilisearch/src/error.rs` follows this pattern:
  - Single enum with ~30+ variants covering all error types
  - Implements `ErrorCode` trait for HTTP status code mapping
  - Uses `#[from]` for automatic conversion from underlying errors
- Domain-specific error types exist (e.g., `AnthropicConfigError`, `AnthropicClientError`) but are wrapped/converted at API boundaries
- A unified error type simplifies the public API - users handle one `Result<T, Error>` type
- Error variants can still be categorized internally (e.g., `Error::Chat(ChatErrorKind)` if needed)
- Matches Rust ecosystem conventions (anyhow for applications, thiserror for libraries)

**Implementation**:
```rust
// In meilisearch-lib/src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    // Configuration errors
    #[error("Invalid configuration: {0}")]
    Config(String),

    // Index errors
    #[error("Index `{0}` not found")]
    IndexNotFound(String),

    // Document errors
    #[error("Document `{0}` not found")]
    DocumentNotFound(String),

    // Task errors
    #[error("Task `{0}` not found")]
    TaskNotFound(u32),

    // Search errors
    #[error("Search failed: {0}")]
    Search(String),

    // Chat errors (wraps provider-specific errors)
    #[error("Chat completion failed: {0}")]
    Chat(String),

    #[error("Chat not configured")]
    ChatNotConfigured,

    // Underlying errors
    #[error(transparent)]
    IndexScheduler(#[from] index_scheduler::Error),

    #[error(transparent)]
    Milli(#[from] meilisearch_types::milli::Error),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl Error {
    /// Returns the HTTP status code that would be returned for this error.
    pub fn status_code(&self) -> u16 {
        match self {
            Self::IndexNotFound(_) | Self::DocumentNotFound(_) | Self::TaskNotFound(_) => 404,
            Self::Config(_) | Self::ChatNotConfigured => 400,
            Self::Chat(_) | Self::Search(_) => 500,
            Self::IndexScheduler(e) => e.error_code().http(),
            Self::Milli(e) => e.error_code().http(),
            Self::Io(_) | Self::Json(_) => 500,
        }
    }

    /// Returns the Meilisearch error code.
    pub fn code(&self) -> meilisearch_types::error::Code {
        use meilisearch_types::error::Code;
        match self {
            Self::IndexNotFound(_) => Code::IndexNotFound,
            Self::DocumentNotFound(_) => Code::DocumentNotFound,
            Self::TaskNotFound(_) => Code::TaskNotFound,
            Self::ChatNotConfigured => Code::ChatNotFound,
            // ... etc
        }
    }
}
```

---

## Notes

- The `meilisearch` binary crate's route handlers are the reference implementation
- Study `crates/meilisearch/src/routes/indexes/documents.rs` for document handling
- Study `crates/meilisearch/src/routes/chats/` for chat completions patterns
- Study `crates/meilisearch/src/search/mod.rs` for search implementation
- Existing `perform_search()` function may be reusable
- Existing provider modules have proven SSE handling
