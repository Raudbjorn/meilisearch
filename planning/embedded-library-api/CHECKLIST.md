# Implementation Checklist

> **Status**: COMPLETE (v1.0.0)
> **Completed**: 2026-01-30
> **Design Decisions**: DD-001 through DD-005 documented in Requirements.md and Tasks.md

## Pre-Implementation

- [x] Read `Requirements.md` to understand scope
- [x] Read `Design.md` to understand architecture
- [x] Read `Tasks.md` to identify current task
- [x] Read `AGENT.md` and `constitution.md` for development guidelines
- [x] Study `index-scheduler` public API
- [x] Study existing route handlers for patterns
- [x] Study existing chat modules (`routes/chats/`)
- [x] Verify build succeeds: `cargo build -p index-scheduler`

## Parallel Track: T-010a (Can Start Immediately)

T-010a was worked on in parallel with Phases 1-3.

## Phase 1: Foundation

### T-001: Create Crate Skeleton
- [x] Create `crates/meilisearch-lib/Cargo.toml`
- [x] Add workspace dependencies
- [x] Create `src/lib.rs` placeholder
- [x] Add to workspace `members` in root `Cargo.toml`
- [x] Verify: `cargo build -p meilisearch-lib`

### T-002: Implement Configuration
- [x] Define `Config` struct
- [x] Implement `ConfigBuilder`
- [x] Add `db_path()` method
- [x] Add `max_index_size()` method
- [x] Add `max_task_db_size()` method
- [x] Implement `build()` with validation
- [x] Implement `to_scheduler_options()`
- [x] Write unit tests
- [x] Verify: `cargo test -p meilisearch-lib config`

### T-003: Implement Error Types
- [x] Define `Error` enum
- [x] Add all error variants
- [x] Implement `thiserror::Error`
- [x] Implement `code()` mapping
- [x] Implement `status_code()` mapping
- [x] Implement `From<index_scheduler::Error>`
- [x] Implement `From<milli::Error>`
- [x] Write unit tests
- [x] Verify: `cargo test -p meilisearch-lib error`

### T-004: Implement MeilisearchLib Core
- [x] Define `MeilisearchLib` struct
- [x] Implement `new(config)` constructor
- [x] Initialize `IndexScheduler`
- [x] Implement `scheduler()` accessor
- [x] Implement `shutdown()` method
- [x] Implement `health()` method
- [x] Implement `set_features()` / `get_features()`
- [x] Add `Send + Sync` bounds
- [x] Write integration test
- [x] Verify: `cargo test -p meilisearch-lib client`

## Phase 1 Gate
- [x] All Phase 1 tests pass
- [x] `cargo clippy -p meilisearch-lib -- -D warnings`
- [x] Code formatted

## Phase 2: Index & Document Operations

### T-005: Implement Index Operations
- [x] Define `IndexView` struct
- [x] Define `IndexStats` struct
- [x] Implement `create_index()`
- [x] Implement `get_index()`
- [x] Implement `delete_index()`
- [x] Implement `index_stats()`
- [x] Write unit tests
- [x] Write integration test
- [x] Verify: `cargo test -p meilisearch-lib indexes`

### T-006: Implement Document Operations
- [x] Implement `add_documents()`
  - [x] NDJSON serialization
  - [x] Content file creation
  - [x] Task registration
- [x] Implement `delete_document()`
- [x] Implement `delete_documents_batch()`
- [x] Implement `delete_all_documents()`
- [x] Write unit tests
- [x] Write integration test
- [x] Verify: `cargo test -p meilisearch-lib documents`

### T-007: Implement Task Operations
- [x] Define `TaskView` struct
- [x] Implement `From<Task>` for `TaskView`
- [x] Implement `get_task()`
- [x] Implement `wait_for_task()`
  - [x] Polling loop
  - [x] Timeout handling
- [x] Write unit tests
- [x] Write integration test
- [x] Verify: `cargo test -p meilisearch-lib tasks`

## Phase 2 Gate
- [x] All Phase 2 tests pass
- [x] No clippy warnings
- [x] Integration tests pass

## Phase 3: Search & Settings

### T-008: Implement Hybrid Search
- [x] Define `SearchQuery` struct
- [x] Define `SearchResult` struct
- [x] Define `HybridQuery` struct
- [x] Implement `search()`
  - [x] Get index from scheduler
  - [x] Build milli search params
  - [x] Execute search
  - [x] Format hits
  - [x] Track processing time
- [x] Implement `build_search_params()` helper
- [x] Implement `format_hits()` helper
- [x] Test: basic text search
- [x] Test: hybrid search
- [x] Test: filter search
- [x] Test: pagination
- [x] Test: field selection
- [x] Verify: `cargo test -p meilisearch-lib search`

### T-009: Implement Settings Operations
- [x] Re-export `Settings` type
- [x] Implement `update_settings()`
- [x] Implement `get_embedders()`
- [x] Implement `update_embedders()`
- [x] Write tests
- [x] Verify: `cargo test -p meilisearch-lib settings`

## Phase 3 Gate
- [x] All Phase 3 tests pass
- [x] Hybrid search works correctly
- [x] Performance acceptable

## Phase 4: Chat Integration

### T-010a: Extract Shared Chat Types (Prerequisite)
- [x] Create `crates/meilisearch-types/src/chat/` module
- [x] Move `ChatCompletionSource` enum to shared module
- [x] Extract `AnthropicConfig` to shared types
- [x] Extract `OpenAiConfig` to shared types
- [x] Update `meilisearch` crate to import from shared types
- [x] Verify: `cargo build -p meilisearch` still works
- [x] Verify: `cargo test -p meilisearch` still passes (47 anthropic tests)

### T-010: Implement Chat Configuration
- [x] Define `ChatConfig` struct
- [x] Define `ChatSource` enum (OpenAI, Anthropic)
- [x] Add `Arc<RwLock<Option<ChatConfig>>>` to MeilisearchLib
- [x] Implement `set_chat_config()`
- [x] Implement `get_chat_config()`
- [x] Implement `clear_chat_config()`
- [x] Implement `save_chat_config(path)` - JSON format (DD-004)
- [x] Implement `load_chat_config(path)`
- [x] Write unit tests for lifecycle
- [x] Verify: `cargo test -p meilisearch-lib chat_config`

### T-011: Implement Chat Completions
- [x] Define `ChatRequest` struct
- [x] Define `ChatResponse` struct
- [x] Define `ChatChunk` enum (for streaming)
- [x] Define `Message` enum
- [x] Implement `chat_completion()`:
  - [x] Get config or error
  - [x] Extract query from messages
  - [x] Search index with hybrid
  - [x] Format context (Liquid templates)
  - [x] Call provider API (reuse existing modules - DD-001)
  - [x] Return response
- [x] Implement `chat_completion_stream()`:
  - [x] Return `impl Stream<Item = Result<ChatChunk, Error>>` (DD-002)
  - [x] Handle OpenAI SSE (reuse existing module)
  - [x] Handle Anthropic SSE (reuse existing module)
- [x] Test: non-streaming completion
- [x] Test: streaming completion
- [x] Test: OpenAI provider
- [x] Test: Anthropic provider
- [x] Test: tool calls
- [x] Verify: `cargo test -p meilisearch-lib chat`

## Phase 4 Gate
- [x] T-010a complete (shared types extracted)
- [x] All Phase 4 tests pass
- [x] Chat completions work with both providers
- [x] Streaming works correctly (`futures::Stream` - DD-002)
- [x] No code duplication with `meilisearch` crate (DD-001)

## Phase 5: Polish & Testing

### T-012: Add Unit Tests
- [x] `test_config_builder_all_options`
- [x] `test_config_validation_errors`
- [x] `test_error_code_mapping_all_variants`
- [x] `test_index_view_serialization`
- [x] `test_search_query_defaults`
- [x] `test_task_view_from_task`
- [x] `test_chat_config_lifecycle`
- [x] `test_chat_config_serialization`

### T-013: Add Integration Tests
- [x] `test_full_index_lifecycle`
- [x] `test_document_add_delete`
- [x] `test_hybrid_search_workflow`
- [x] `test_task_wait`
- [x] `test_chat_completion_workflow`
- [x] `test_concurrent_operations`
- [x] `test_error_scenarios`

### T-014: Add Documentation
- [x] Module-level docs with examples
- [x] Document all public types
- [x] Document all public methods
- [x] Add `# Examples` sections
- [x] Add `# Errors` sections
- [x] Create README.md
- [x] `cargo doc -p meilisearch-lib` passes
- [x] `cargo test --doc -p meilisearch-lib` passes

## Final Gate

- [x] All tests pass: `cargo test -p meilisearch-lib` (75 unit + 17 integration, 2 ignored requiring external services)
- [x] No warnings: `cargo clippy -p meilisearch-lib -- -D warnings`
- [x] Formatted: `cargo fmt -p meilisearch-lib`
- [x] Documentation complete: `cargo doc -p meilisearch-lib`
- [x] Ready for review

## Post-Implementation

- [ ] Manual testing with sample application
- [ ] Performance comparison with HTTP API
- [ ] API review for ergonomics
- [ ] Consider publishing to crates.io
