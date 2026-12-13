# Embedded Library API Requirements

## Document Information

| Field | Value |
|-------|-------|
| Feature | Embedded Library API (Direct Crate Interface) |
| Version | 0.3.0 |
| Status | Ready for Implementation |
| Author | Claude Code |
| Created | 2026-01-30 |
| Updated | 2026-01-30 |

## 1. Overview

### 1.1 Purpose

Enable Rust applications to use Meilisearch as an embedded library, bypassing HTTP entirely. This provides a direct programmatic interface that eliminates network overhead, authentication requirements, and TCP port allocation.

### 1.2 Problem Statement

Currently, integrating Meilisearch into a Rust application requires:
- Running Meilisearch as a separate process
- Allocating a TCP port
- Configuring authentication (API keys)
- HTTP request/response serialization overhead
- Network latency (even on localhost)

For applications where Meilisearch is tightly coupled (same codebase, same process), this architecture introduces unnecessary complexity and overhead.

### 1.3 Proposed Solution

Create a `meilisearch-lib` crate that exposes operations through direct Rust function calls. Applications can:
- Import `meilisearch-lib` as a dependency
- Initialize an embedded Meilisearch instance
- Call methods directly (no HTTP, no auth, no serialization)
- Share the same process memory and resources
- Use in-memory configuration with optional disk persistence

### 1.4 Target Endpoints

Based on actual application usage patterns, this library focuses on:

| Category | Endpoints | Priority |
|----------|-----------|----------|
| **System** | `GET /health` | P0 |
| **Features** | `PATCH /experimental-features` | P0 |
| **Index CRUD** | `GET/POST/DELETE /indexes/{name}` | P0 |
| **Index Stats** | `GET /indexes/{name}/stats` | P0 |
| **Documents** | `POST /indexes/{name}/documents` | P0 |
| **Documents** | `DELETE /indexes/{name}/documents/{id}` | P0 |
| **Documents** | `POST /indexes/{name}/documents/delete-batch` | P0 |
| **Documents** | `DELETE /indexes/{name}/documents` (clear) | P0 |
| **Settings** | `PATCH /indexes/{name}/settings` | P0 |
| **Embedders** | `GET/PATCH /indexes/{name}/settings/embedders` | P0 |
| **Search** | `POST /indexes/{name}/search` (hybrid) | P0 |
| **Tasks** | `GET /tasks/{uid}` (polling) | P0 |
| **Chat Config** | In-memory config (replaces workspace CRUD) | P1 |
| **Chat Completions** | `POST /chats/{workspace}/chat/completions` | P1 |

### 1.5 Scope

**In Scope:**
- Core index operations (CRUD)
- Document operations (add, update, delete, batch delete, clear)
- Settings management (including embedders for hybrid search)
- Hybrid search (semantic + keyword)
- Task management (get, wait for completion)
- Experimental features toggle
- Health check
- **Chat completions with in-memory configuration**

**Out of Scope:**
- Workspace persistence (replaced by in-memory + optional file persistence)
- Multi-tenancy/API key simulation
- Clustering/network features (Enterprise Edition)
- Snapshots, dumps (server-oriented features)
- Multi-search, facet-search, similar (can add later if needed)

### 1.6 Stakeholders

| Stakeholder | Interest |
|-------------|----------|
| Rust Application Developers | Embed search without running separate server |
| RAG Application Builders | Embedded search + chat without HTTP overhead |
| Edge/Embedded Deployments | Single binary deployment |
| Testing Scenarios | In-process testing without network |

## 2. Functional Requirements

### 2.1 Instance Management

#### FR-INST-001: Instance Creation
**WHEN** a user calls `MeilisearchLib::new(config)`
**THEN** the system SHALL initialize an IndexScheduler with the provided configuration
**AND** the system SHALL NOT start any HTTP server or listen on any port

#### FR-INST-002: Configuration Options
**WHEN** creating a MeilisearchLib instance
**THEN** the system SHALL accept configuration for:
- Database path (required)
- Max index size (optional, default: 100GB)
- Max task database size (optional, default: 10GB)
- Experimental features (optional)

#### FR-INST-003: Graceful Shutdown
**WHEN** the MeilisearchLib instance is dropped
**THEN** the system SHALL wait for in-progress tasks to complete (with timeout)
**AND** the system SHALL flush all pending writes
**AND** the system SHALL close LMDB environments cleanly

### 2.2 System Operations

#### FR-SYS-001: Health Check
**WHEN** `lib.health()` is called
**THEN** the system SHALL return health status (always available for embedded)

#### FR-SYS-002: Experimental Features
**WHEN** `lib.set_features(features)` is called
**THEN** the system SHALL enable/disable experimental features:
- `vector_store` - for semantic/hybrid search
- `score_details` - for ranking explanations
- Other runtime toggleable features

**WHEN** `lib.get_features()` is called
**THEN** the system SHALL return current feature flags

### 2.3 Index Operations

#### FR-IDX-001: Create Index
**WHEN** `lib.create_index(uid, primary_key)` is called
**THEN** the system SHALL register an IndexCreation task
**AND** the system SHALL return a Task reference

#### FR-IDX-002: Get Index
**WHEN** `lib.get_index(uid)` is called
**THEN** the system SHALL return the IndexView if it exists
**OR** return `IndexNotFound` error if it does not exist

#### FR-IDX-003: Delete Index
**WHEN** `lib.delete_index(uid)` is called
**THEN** the system SHALL register an IndexDeletion task
**AND** the system SHALL return a Task reference

#### FR-IDX-004: Get Index Stats
**WHEN** `lib.index_stats(uid)` is called
**THEN** the system SHALL return IndexStats including:
- Number of documents
- Field distribution
- Is indexing flag

### 2.4 Document Operations

#### FR-DOC-001: Add/Update Documents
**WHEN** `lib.add_documents(uid, documents, primary_key)` is called
**THEN** the system SHALL register a DocumentAdditionOrUpdate task
**AND** the system SHALL accept documents as `Vec<serde_json::Value>` or iterator
**AND** the system SHALL return a Task reference

#### FR-DOC-002: Delete Document
**WHEN** `lib.delete_document(uid, document_id)` is called
**THEN** the system SHALL register a DocumentDeletion task
**AND** the system SHALL return a Task reference

#### FR-DOC-003: Delete Documents Batch
**WHEN** `lib.delete_documents_batch(uid, document_ids)` is called
**THEN** the system SHALL register a DocumentDeletion task for multiple documents
**AND** the system SHALL accept document IDs as `Vec<String>`
**AND** the system SHALL return a Task reference

#### FR-DOC-004: Delete All Documents
**WHEN** `lib.delete_all_documents(uid)` is called
**THEN** the system SHALL register a DocumentClear task
**AND** the system SHALL return a Task reference

### 2.5 Search Operations

#### FR-SEARCH-001: Hybrid Search
**WHEN** `lib.search(uid, query)` is called
**THEN** the system SHALL execute the search synchronously
**AND** the system SHALL return SearchResult with hits, processing time
**AND** the system SHALL support hybrid search parameters:
- q (query string for keyword matching)
- vector (embedding vector for semantic matching)
- hybrid (configuration for combining keyword + semantic)
- filter (attribute-based filtering)
- offset/limit (pagination)
- attributes_to_retrieve (field selection)

**NOTE**: Primary use case is hybrid search combining embeddings with keyword matching

### 2.6 Task Operations

#### FR-TASK-001: Get Task
**WHEN** `lib.get_task(task_id)` is called
**THEN** the system SHALL return the TaskView with status, details, duration
**OR** return `TaskNotFound` error

#### FR-TASK-002: Wait for Task
**WHEN** `lib.wait_for_task(task_id, timeout)` is called
**THEN** the system SHALL poll until task completes or timeout
**AND** the system SHALL return final TaskView
**NOTE**: This is a convenience method combining polling with get_task

### 2.7 Settings Operations

#### FR-SET-001: Update Settings
**WHEN** `lib.update_settings(uid, settings)` is called
**THEN** the system SHALL register a SettingsUpdate task
**AND** the system SHALL merge provided settings with existing
**AND** the system SHALL return a Task reference

#### FR-SET-002: Get/Update Embedders
**WHEN** `lib.get_embedders(uid)` is called
**THEN** the system SHALL return the current embedder configuration

**WHEN** `lib.update_embedders(uid, embedders)` is called
**THEN** the system SHALL register a SettingsUpdate task for embedders
**AND** the system SHALL return a Task reference

**NOTE**: Embedder configuration is critical for hybrid search functionality

### 2.8 Chat Configuration

#### FR-CHAT-001: In-Memory Chat Configuration
**THE SYSTEM** SHALL provide an in-memory `ChatConfig` struct that replaces workspace LMDB persistence.

**ChatConfig** SHALL contain:
- `source`: Provider type (OpenAI, Anthropic, etc.)
- `api_key`: Provider API key
- `base_url`: Optional custom endpoint
- `model`: Model identifier
- `system_prompt`: Optional default system prompt
- `prompts`: Optional custom prompt templates

#### FR-CHAT-002: Configuration Lifecycle
**WHEN** `lib.set_chat_config(config)` is called
**THEN** the system SHALL store the configuration in memory
**AND** the configuration SHALL be available for chat completions

**WHEN** `lib.get_chat_config()` is called
**THEN** the system SHALL return the current ChatConfig or None

**WHEN** `lib.clear_chat_config()` is called
**THEN** the system SHALL remove the in-memory configuration

#### FR-CHAT-003: Optional Disk Persistence
**WHEN** `lib.save_chat_config(path)` is called
**THEN** the system SHALL serialize ChatConfig to the specified file path
**AND** the system SHALL use JSON format (per DD-004)

**WHEN** `lib.load_chat_config(path)` is called
**THEN** the system SHALL deserialize ChatConfig from the file path
**AND** the system SHALL set it as the active configuration

**NOTE**: Disk persistence is optional convenience; primary storage is in-memory

### 2.9 Chat Completions

#### FR-CHAT-004: Chat Completion Request
**WHEN** `lib.chat_completion(request)` is called
**THEN** the system SHALL execute the RAG pipeline:
1. Use configured embedder to vectorize the query
2. Search the configured index with hybrid search
3. Format search results as context
4. Send prompt + context to configured LLM provider
5. Return LLM response

**AND** the request SHALL support:
- `messages`: Conversation history
- `index_uid`: Index to search for context
- `stream`: Whether to stream response
- `tool_call`: Optional tool/function definitions

#### FR-CHAT-005: Streaming Chat Completion
**WHEN** `lib.chat_completion_stream(request)` is called
**THEN** the system SHALL return `impl Stream<Item = Result<ChatChunk, Error>>` (per DD-002)
**AND** chunks SHALL follow OpenAI-compatible format
**AND** the system SHALL handle provider-specific SSE translation (e.g., Anthropic) using existing modules (per DD-003)

## 3. Non-Functional Requirements

### 3.1 Performance Requirements

#### NFR-PERF-001: Zero Serialization Overhead
**WHERE** library methods are called
**THE SYSTEM** SHALL NOT serialize/deserialize to JSON for internal operations
**AND** SHALL pass Rust types directly to IndexScheduler

#### NFR-PERF-002: Search Latency Parity
**WHERE** search operations are performed
**THE SYSTEM** SHALL have equivalent or better latency than HTTP API
**GIVEN** the elimination of network and serialization overhead

#### NFR-PERF-003: Memory Sharing
**WHERE** documents are indexed
**THE SYSTEM** SHOULD accept references or iterators to avoid unnecessary copies
**AND** SHOULD support zero-copy patterns where possible

### 3.2 API Design Requirements

#### NFR-API-001: Ergonomic Rust Interface
**THE SYSTEM** SHALL provide idiomatic Rust APIs:
- Async methods (async fn) for I/O-bound operations
- Sync alternatives where appropriate
- Builder patterns for complex queries
- Strong typing over stringly-typed parameters

#### NFR-API-002: Error Handling
**THE SYSTEM** SHALL define a unified `Error` enum covering all operations (per DD-005)
**AND** errors SHALL implement `ErrorCode` trait for HTTP status code mapping
**AND** errors SHALL implement `std::error::Error` and `thiserror::Error`
**AND** errors SHALL use `#[from]` for automatic conversion from underlying error types

#### NFR-API-003: Type Compatibility
**WHERE** request/response types are used
**THE SYSTEM** SHALL use the same types as `meilisearch_types` crate
**AND** SHALL maintain serde compatibility for logging/debugging

### 3.3 Compatibility Requirements

#### NFR-COMPAT-001: API Parity
**THE SYSTEM** SHALL support all operations available in HTTP API v1.x
**EXCEPT** operations explicitly marked out of scope

#### NFR-COMPAT-002: Feature Flags
**THE SYSTEM** SHALL respect experimental feature toggles
**AND** SHALL allow enabling/disabling features at runtime

#### NFR-COMPAT-003: Semver Stability
**THE SYSTEM** SHALL follow semantic versioning
**AND** SHALL not break API between minor versions

### 3.4 Integration Requirements

#### NFR-INT-001: Optional HTTP Server
**THE SYSTEM** SHALL allow starting an HTTP server alongside library usage
**SO THAT** applications can expose Meilisearch API to external clients if needed

#### NFR-INT-002: Shared Instance
**THE SYSTEM** SHALL allow sharing a MeilisearchLib instance across threads
**AND** the instance SHALL be `Send + Sync`

## 4. Design Constraints

### 4.1 Architectural Constraints

#### DC-001: Reuse IndexScheduler
**THE SYSTEM** SHALL be built on top of the existing `index_scheduler` crate
**AND** SHALL NOT duplicate core functionality

#### DC-002: No Forking
**THE SYSTEM** SHALL be maintained as part of the Meilisearch repository
**AND** SHALL not require forking Meilisearch

#### DC-003: Minimal Dependencies
**THE SYSTEM** SHALL not introduce dependencies not already in Meilisearch
**EXCEPT** where justified by significant ergonomic improvement

### 4.2 Implementation Constraints

#### DC-004: Single Crate
**THE SYSTEM** SHALL be implemented as a single crate: `meilisearch-lib`
**AND** SHALL re-export necessary types from `meilisearch_types`

## 5. Acceptance Criteria

### AC-001: Basic Index Operations
- [ ] Create index with `lib.create_index("docs", Some("id"))`
- [ ] Verify index exists with `lib.get_index("docs")`
- [ ] Delete index with `lib.delete_index("docs")`
- [ ] All operations complete without HTTP server running

### AC-002: Document Indexing
- [ ] Add documents with `lib.add_documents("docs", docs, None)`
- [ ] Wait for task completion with `lib.wait_for_task(task_id, Duration::from_secs(30))`
- [ ] Verify task status is `succeeded`
- [ ] Get index stats shows correct document count

### AC-003: Hybrid Search
- [ ] Configure embedder settings for vector search
- [ ] Execute hybrid search combining keyword + semantic
- [ ] Verify hits returned with expected fields
- [ ] Verify filters work correctly with hybrid search

### AC-004: Chat Configuration
- [ ] Set chat config with `lib.set_chat_config(config)`
- [ ] Retrieve chat config with `lib.get_chat_config()`
- [ ] Save config to disk with `lib.save_chat_config(path)`
- [ ] Load config from disk with `lib.load_chat_config(path)`
- [ ] Clear config with `lib.clear_chat_config()`

### AC-005: Chat Completions
- [ ] Execute RAG pipeline with `lib.chat_completion(request)`
- [ ] Streaming response works with `lib.chat_completion_stream(request)`
- [ ] Provider translation (OpenAI, Anthropic) works correctly
- [ ] Tool calls are supported in responses

### AC-006: No Network Required
- [ ] All tests pass without any TCP listeners
- [ ] No port allocation errors
- [ ] No authentication configured or required for Meilisearch operations

## 6. API Sketch

```rust
use futures::StreamExt; // For .next() on streams (DD-002)
use meilisearch_lib::{
    MeilisearchLib, Config, SearchQuery, ChatConfig, ChatRequest, ChatSource, Error
};
use serde_json::json;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Error> {
    // Initialize embedded instance
    let config = Config::builder()
        .db_path("/tmp/meilisearch-data")
        .build();

    let meili = MeilisearchLib::new(config).await?;

    // Enable vector store feature
    meili.set_features(Features { vector_store: true, ..Default::default() }).await?;

    // Create index
    let task = meili.create_index("docs", Some("id")).await?;
    meili.wait_for_task(task.uid, Duration::from_secs(10)).await?;

    // Configure embedder for hybrid search
    let task = meili.update_embedders("docs", embedders_config).await?;
    meili.wait_for_task(task.uid, Duration::from_secs(60)).await?;

    // Add documents
    let docs = vec![
        json!({"id": "doc1", "content": "Rust is a systems programming language"}),
        json!({"id": "doc2", "content": "Python is great for data science"}),
    ];
    let task = meili.add_documents("docs", docs, None).await?;
    meili.wait_for_task(task.uid, Duration::from_secs(30)).await?;

    // Hybrid search (keyword + semantic)
    let results = meili.search("docs", SearchQuery {
        q: Some("programming language".into()),
        hybrid: Some(HybridQuery { semantic_ratio: 0.5, embedder: "default".into() }),
        limit: Some(10),
        ..Default::default()
    }).await?;

    println!("Found {} hits", results.hits.len());

    // Configure chat (in-memory, replaces workspace persistence) (DD-001)
    meili.set_chat_config(ChatConfig {
        source: ChatSource::Anthropic,
        api_key: std::env::var("ANTHROPIC_API_KEY")?,
        model: "claude-sonnet-4-20250514".into(),
        system_prompt: Some("You are a helpful assistant.".into()),
        ..Default::default()
    });

    // Optionally persist to disk as JSON (DD-004)
    meili.save_chat_config("/tmp/chat-config.json")?;

    // RAG chat completion (non-streaming)
    let response = meili.chat_completion(ChatRequest {
        messages: vec![Message::user("What programming languages did you find?")],
        index_uid: "docs".into(),
    }).await?;

    println!("Assistant: {}", response.content);

    // RAG chat completion (streaming - DD-002)
    // Returns impl Stream<Item = Result<ChatChunk, Error>>
    let mut stream = meili.chat_completion_stream(ChatRequest {
        messages: vec![Message::user("Tell me more about Rust")],
        index_uid: "docs".into(),
    });

    while let Some(chunk) = stream.next().await {
        match chunk? {
            ChatChunk::Content(text) => print!("{}", text),
            ChatChunk::ToolCall { name, arguments } => {
                println!("\n[Tool call: {} with {}]", name, arguments);
            }
            ChatChunk::Done { usage } => {
                println!("\n[Done. Tokens: {}]", usage.total_tokens);
            }
        }
    }

    // Graceful shutdown
    meili.shutdown().await?;

    Ok(())
}
```

## 7. Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| `index-scheduler` | workspace | Core scheduling and index management |
| `meilisearch-types` | workspace | Shared type definitions |
| `milli` | workspace | Search engine core |
| `serde` | 1.x | Serialization (for user-facing types) |
| `serde_json` | 1.x | JSON document handling (DD-004) |
| `tokio` | 1.x | Async runtime, mpsc channels (DD-002) |
| `futures` | 0.3.x | Stream trait for streaming API (DD-002) |
| `thiserror` | 2.x | Error definitions (DD-005) |

## 8. Design Decisions

This section documents resolved architectural decisions based on existing Meilisearch codebase patterns.

### DD-001: Chat Configuration Location

**Decision**: Chat configuration SHALL be integrated into `MeilisearchLib` as an internal field.

**Rationale**:
- Chat completion requires direct access to IndexScheduler for hybrid search execution
- Tight coupling between chat config and index operations (embedder settings, search parameters)
- Single-facade pattern provides cleaner API for library users
- Avoids passing multiple objects for related operations

**Implementation**:
```rust
pub struct MeilisearchLib {
    scheduler: Arc<IndexScheduler>,
    chat_config: Arc<RwLock<Option<ChatConfig>>>,
    // ...
}
```

### DD-002: Streaming Implementation

**Decision**: Public API SHALL use `futures::Stream`, with internal `tokio::sync::mpsc` for implementation.

**Rationale**:
- `futures::Stream` is the standard Rust async streaming interface
- Enables idiomatic async iteration: `while let Some(chunk) = stream.next().await`
- Supports stream combinators (`.map()`, `.filter()`, `.take()`)
- Consistent with `routes/chats/anthropic.rs` which implements `Stream` trait
- Internal mpsc channel matches existing chat_completions.rs pattern (line 702)

**Implementation**:
```rust
pub fn chat_completion_stream(&self, request: ChatRequest)
    -> impl Stream<Item = Result<ChatChunk, Error>> + Send + '_
```

### DD-003: Provider Abstraction

**Decision**: Reuse existing provider modules via internal imports; do not duplicate code.

**Rationale**:
- `routes/chats/anthropic.rs` contains 700+ lines of battle-tested Anthropic handling:
  - OpenAI ↔ Anthropic request/response format conversion
  - SSE event stream translation
  - Tool call accumulation and mapping
- `routes/chats/config.rs` provides OpenAI-compatible provider abstraction (OpenAI, Mistral, vLLM, Azure)
- Complex edge cases already handled (streaming errors, partial JSON in tool calls)
- Code reuse ensures bug fixes propagate

**Implementation**:
- Import conversion functions from existing modules
- Expose through library-specific trait if extension needed
- Consider making `routes/chats` modules pub(crate) or extracting to shared crate if needed

### DD-004: Configuration File Format

**Decision**: Use JSON format for chat configuration disk persistence.

**Rationale**:
- `serde_json` already a workspace dependency; no additional crates required
- Consistent with Meilisearch patterns (settings, documents, dumps all use JSON)
- Simpler programmatic read/write vs TOML
- Most API users already working with JSON in their applications

**Implementation**:
```rust
pub fn save_chat_config(&self, path: impl AsRef<Path>) -> Result<(), Error> {
    let config = self.chat_config.read()?;
    let json = serde_json::to_string_pretty(&config)?;
    std::fs::write(path, json)?;
    Ok(())
}
```

### DD-005: Error Handling Strategy

**Decision**: Use a unified `Error` enum with clear categorical organization.

**Rationale**:
- Consistent with Meilisearch patterns:
  - `index_scheduler::Error` - single enum with 40+ variants
  - `MeilisearchHttpError` - single enum covering all HTTP-related errors
- Single `Result<T, Error>` type simplifies library usage
- Use `#[from]` derives for automatic conversion from underlying errors
- Implement `ErrorCode` trait for HTTP status code mapping (compatibility with HTTP layer)

**Implementation**:
```rust
#[derive(Debug, thiserror::Error)]
pub enum Error {
    // Instance errors
    #[error("Failed to initialize instance: {0}")]
    Initialization(String),

    // Index errors
    #[error("Index `{0}` not found")]
    IndexNotFound(String),
    #[error("Index `{0}` already exists")]
    IndexAlreadyExists(String),

    // Task errors
    #[error("Task `{0}` not found")]
    TaskNotFound(u32),

    // Search errors
    #[error(transparent)]
    Search(#[from] milli::Error),

    // Chat errors
    #[error("Chat configuration not set")]
    ChatConfigNotSet,
    #[error("Provider error: {0}")]
    Provider(String),

    // Underlying errors
    #[error(transparent)]
    Scheduler(#[from] index_scheduler::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl ErrorCode for Error {
    fn error_code(&self) -> Code { /* map to meilisearch_types::error::Code */ }
}
```

## 9. Risks

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| IndexScheduler API changes | Medium | High | Pin to specific internal API version, add integration tests |
| LLM provider API changes | Medium | Medium | Abstract provider interface, reuse existing Anthropic/OpenAI modules |
| Chat context management | Medium | Medium | Clear documentation on config lifecycle |
| Thread safety (chat state) | Low | High | Use Arc<RwLock> or similar for config access |
| Scope creep | Medium | Medium | Strict adherence to focused endpoint list |

## 10. Traceability Matrix

| Requirement | Design Section | Task(s) |
|-------------|----------------|---------|
| FR-INST-001, FR-INST-002 | MeilisearchLib initialization | T-002 (Config), T-004 (Core) |
| FR-INST-003 | Graceful shutdown | T-004 (Core) |
| FR-SYS-001, FR-SYS-002 | Health, experimental features | T-004 (Core) |
| FR-IDX-001..004 | Index CRUD, stats | T-005 (Index Operations) |
| FR-DOC-001..004 | Document add/delete | T-006 (Document Operations) |
| FR-SEARCH-001 | Hybrid search | T-008 (Hybrid Search) |
| FR-TASK-001, FR-TASK-002 | Task get/wait | T-007 (Task Operations) |
| FR-SET-001, FR-SET-002 | Settings, embedders | T-009 (Settings Operations) |
| FR-CHAT-001..003 | Chat config lifecycle | T-010 (Chat Configuration) |
| FR-CHAT-004, FR-CHAT-005 | Chat completions | T-011 (Chat Completions) |
| NFR-API-002 | Error handling | T-003 (Error Types) |
| NFR-INT-002 | Thread safety | T-004 (Core - Send + Sync) |
| DC-001, DC-004 | Crate structure | T-001 (Crate Skeleton) |
| DD-001 | Chat config in MeilisearchLib | T-004, T-010 |
| DD-002 | Stream implementation | T-011 |
| DD-003 | Provider reuse | T-011 |
| DD-004 | JSON config format | T-010 |
| DD-005 | Unified error enum | T-003 |
