# Embedded Library API - Technical Design

## Document Information

| Field | Value |
|-------|-------|
| Feature | Embedded Library API (Direct Crate Interface) |
| Version | 0.2.0 |
| Status | Draft |
| Author | Claude Code |
| Created | 2026-01-30 |
| Updated | 2026-01-30 |
| Implements | Requirements.md v0.2.0 |

## 1. Architecture Overview

### 1.1 Current Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    External Application                      │
└─────────────────────────────────────────────────────────────┘
                              │
                              │ HTTP (localhost:7700)
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                   meilisearch (binary)                       │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                 routes/ (actix-web)                   │  │
│  │   • Auth middleware (API keys)                        │  │
│  │   • JSON deserialization                              │  │
│  │   • Request validation                                │  │
│  │   • HTTP response formatting                          │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                               │
│                              ▼                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              index-scheduler (crate)                  │  │
│  │   • Task queue management                             │  │
│  │   • Index lifecycle                                   │  │
│  │   • Background processing                             │  │
│  │   • Workspace persistence (LMDB)                      │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                               │
│                              ▼                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                   milli (crate)                       │  │
│  │   • Search engine core                                │  │
│  │   • LMDB storage                                      │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 1.2 Proposed Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    External Application                      │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              Application Code                         │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                               │
│                              │ Direct Rust calls (no HTTP)   │
│                              ▼                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │            meilisearch-lib (NEW CRATE)                │  │
│  │   • Ergonomic Rust API                                │  │
│  │   • Type-safe operations                              │  │
│  │   • No auth required                                  │  │
│  │   • No serialization overhead                         │  │
│  │   • In-memory chat configuration                      │  │
│  │   • LLM provider integration (OpenAI, Anthropic)      │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                               │
│                              ▼                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              index-scheduler (crate)                  │  │
│  │   • Task queue management                             │  │
│  │   • Index lifecycle                                   │  │
│  │   • Background processing                             │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                               │
│                              ▼                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                   milli (crate)                       │  │
│  │   • Search engine core                                │  │
│  │   • LMDB storage                                      │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 1.3 Chat Flow Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                  Chat Completion Request                     │
│     messages: [user: "What products match X?"]               │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                     MeilisearchLib                           │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  ChatConfig (in-memory)                               │  │
│  │    • source: Anthropic                                │  │
│  │    • api_key: sk-...                                  │  │
│  │    • model: claude-sonnet-4-20250514                  │  │
│  │    • prompts: {system, search_description, ...}       │  │
│  │    • index_configs: {index_uid → ChatIndexConfig}     │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                               │
│                              ▼                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  RAG Pipeline                                         │  │
│  │    1. Extract query from messages                     │  │
│  │    2. Hybrid search (keyword + semantic)              │  │
│  │    3. Format context via document templates           │  │
│  │    4. Build LLM request with system prompt            │  │
│  │    5. Stream response from provider                   │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                               │
│                              ▼                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  Provider Client (OpenAI / Anthropic)                 │  │
│  │    • SSE streaming                                    │  │
│  │    • Tool call handling                               │  │
│  │    • Response normalization                           │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 1.4 Design Principles

1. **Thin Wrapper**: `meilisearch-lib` wraps `index-scheduler`, not duplicates it
2. **No HTTP**: Zero network code for Meilisearch operations
3. **Async-Only**: All I/O operations are async (tokio)
4. **Type Reuse**: Use `meilisearch_types` for all request/response types
5. **Error Transparency**: Errors map cleanly to HTTP codes for debugging
6. **In-Memory Chat Config**: Replace LMDB workspace persistence with memory + optional file

## 2. Crate Structure

### 2.1 File Layout

```
crates/meilisearch-lib/
├── Cargo.toml
├── src/
│   ├── lib.rs              # Public API exports
│   ├── client.rs           # MeilisearchLib struct
│   ├── config.rs           # Configuration builder
│   ├── error.rs            # Error types
│   ├── indexes/
│   │   ├── mod.rs          # Index operations
│   │   ├── documents.rs    # Document operations
│   │   ├── search.rs       # Hybrid search
│   │   └── settings.rs     # Settings & embedders
│   ├── tasks.rs            # Task operations
│   └── chat/
│       ├── mod.rs          # Chat module exports
│       ├── config.rs       # ChatConfig struct
│       ├── completions.rs  # Chat completion pipeline
│       └── providers/
│           ├── mod.rs      # Provider trait
│           ├── openai.rs   # OpenAI client
│           └── anthropic.rs # Anthropic client
└── tests/
    ├── indexes.rs
    ├── documents.rs
    ├── search.rs
    ├── chat.rs
    └── integration.rs
```

### 2.2 Dependencies (Cargo.toml)

```toml
[package]
name = "meilisearch-lib"
version = "0.1.0"
edition = "2021"
description = "Embedded Meilisearch library for direct Rust integration"
license = "MIT"

[dependencies]
# Workspace crates
index-scheduler = { path = "../index-scheduler" }
meilisearch-types = { path = "../meilisearch-types" }
milli = { path = "../milli" }
file-store = { path = "../file-store" }

# External
tokio = { version = "1", features = ["sync", "time", "fs"] }
tokio-stream = "0.1"
futures = "0.3"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tracing = "0.1"
uuid = { version = "1", features = ["v4"] }
time = { version = "0.3", features = ["serde"] }
async-trait = "0.1"
reqwest = { version = "0.12", features = ["json", "stream"] }
reqwest-eventsource = "0.6"
liquid = "0.26"  # For Liquid template rendering (chat document formatting)
roaring = "0.10"  # For RoaringBitmap used in search results
byte-unit = "5"   # For byte size handling in configuration
http-client = { path = "../http-client" }  # For IP policy configuration

[dev-dependencies]
tokio = { version = "1", features = ["full", "test-util"] }
tempfile = "3"
```

## 3. Core Components

### 3.1 MeilisearchLib (Main Entry Point)

```rust
// src/client.rs

use crate::chat::{ChatConfig, ChatIndexConfig};
use index_scheduler::IndexScheduler;
use meilisearch_types::features::RuntimeTogglableFeatures;
use std::sync::{Arc, RwLock};

/// Embedded Meilisearch instance for direct Rust integration.
pub struct MeilisearchLib {
    /// The underlying index scheduler
    scheduler: Arc<IndexScheduler>,
    /// Configuration used to create this instance
    config: Config,
    /// Runtime feature toggles
    features: Arc<RwLock<RuntimeTogglableFeatures>>,
    /// In-memory chat configuration (replaces workspace persistence)
    chat_config: Arc<RwLock<Option<ChatConfig>>>,
}

impl MeilisearchLib {
    /// Create a new embedded Meilisearch instance.
    pub async fn new(config: Config) -> Result<Self, Error> {
        let options = config.to_scheduler_options()?;
        let (scheduler, _) = IndexScheduler::new(options)?;

        Ok(Self {
            scheduler: Arc::new(scheduler),
            config,
            features: Arc::new(RwLock::new(RuntimeTogglableFeatures::default())),
            chat_config: Arc::new(RwLock::new(None)),
        })
    }

    /// Get a reference to the underlying IndexScheduler.
    pub fn scheduler(&self) -> &IndexScheduler {
        &self.scheduler
    }

    /// Gracefully shut down the instance.
    pub async fn shutdown(self) -> Result<(), Error> {
        drop(self.scheduler);
        Ok(())
    }

    // System operations

    /// Check instance health (always available for embedded).
    pub fn health(&self) -> Health {
        Health { status: "available".to_string() }
    }

    /// Get current experimental features.
    pub fn get_features(&self) -> RuntimeTogglableFeatures {
        self.features.read().unwrap().clone()
    }

    /// Set experimental features.
    pub fn set_features(&self, features: RuntimeTogglableFeatures) {
        *self.features.write().unwrap() = features;
    }
}

// Make it thread-safe
unsafe impl Send for MeilisearchLib {}
unsafe impl Sync for MeilisearchLib {}

#[derive(Debug, Clone, Serialize)]
pub struct Health {
    pub status: String,
}
```

### 3.2 Configuration

```rust
// src/config.rs

use std::path::PathBuf;

/// Configuration for embedded Meilisearch instance.
#[derive(Debug, Clone)]
pub struct Config {
    /// Path to the database directory
    pub db_path: PathBuf,
    /// Maximum size of index databases (default: 100GB)
    pub max_index_size: usize,
    /// Maximum size of task database (default: 10GB)
    pub max_task_db_size: usize,
}

impl Config {
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::default()
    }

    pub(crate) fn to_scheduler_options(&self) -> Result<index_scheduler::IndexSchedulerOptions, Error> {
        use milli::update::IndexerConfig;
        use std::sync::Arc;

        let db_path = &self.db_path;

        Ok(index_scheduler::IndexSchedulerOptions {
            version_file_path: db_path.join("VERSION"),
            auth_path: db_path.join("auth"),
            tasks_path: db_path.join("tasks"),
            update_file_path: db_path.join("update_files"),
            indexes_path: db_path.join("indexes"),
            snapshots_path: db_path.join("snapshots"),
            dumps_path: db_path.join("dumps"),
            cli_webhook_url: None,
            cli_webhook_authorization: None,
            task_db_size: self.max_task_db_size,
            index_base_map_size: self.max_index_size / 10, // Start smaller, grow as needed
            enable_mdb_writemap: cfg!(target_os = "linux"),
            index_growth_amount: 10 * 1024 * 1024 * 1024, // 10GB growth increments
            index_count: 100, // Max concurrent open indexes
            indexer_config: Arc::new(IndexerConfig::default()),
            autobatching_enabled: true,
            cleanup_enabled: true,
            max_number_of_tasks: 1_000_000,
            max_number_of_batched_tasks: 100,
            batched_tasks_size_limit: 100 * 1024 * 1024 * 1024, // 100GB
            export_default_payload_size_bytes: byte_unit::Byte::from_u64(20 * 1024 * 1024), // 20MB
            instance_features: Default::default(),
            auto_upgrade: false, // Embedded lib handles versioning explicitly
            embedding_cache_cap: 1000,
            ip_policy: http_client::policy::IpPolicy::default(),
            experimental_no_snapshot_compaction: false,
        })
    }
}

#[derive(Debug, Clone, Default)]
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

    pub fn max_index_size(mut self, size: usize) -> Self {
        self.max_index_size = Some(size);
        self
    }

    pub fn max_task_db_size(mut self, size: usize) -> Self {
        self.max_task_db_size = Some(size);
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

### 3.3 Error Types

```rust
// src/error.rs

use meilisearch_types::error::Code;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("database path is required")]
    MissingDbPath,

    #[error("index `{0}` not found")]
    IndexNotFound(String),

    #[error("task `{0}` not found")]
    TaskNotFound(u32),

    #[error("task {0} timed out after {1:?}")]
    TaskTimeout(u32, std::time::Duration),

    #[error("chat not configured")]
    ChatNotConfigured,

    #[error("chat provider error: {0}")]
    ChatProvider(String),

    #[error("scheduler error: {0}")]
    Scheduler(#[from] index_scheduler::Error),

    #[error("search error: {0}")]
    Milli(#[from] milli::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("internal error: {0}")]
    Internal(String),
}

impl Error {
    pub fn code(&self) -> Code {
        match self {
            Error::MissingDbPath => Code::BadRequest,
            Error::IndexNotFound(_) => Code::IndexNotFound,
            Error::TaskNotFound(_) => Code::TaskNotFound,
            Error::TaskTimeout(_, _) => Code::TaskNotFound,
            Error::ChatNotConfigured => Code::BadRequest,
            Error::ChatProvider(_) => Code::Internal,
            Error::Scheduler(e) => e.error_code(),
            Error::Milli(_) => Code::Internal,
            Error::Io(_) => Code::Internal,
            Error::Json(_) => Code::BadRequest,
            Error::Internal(_) => Code::Internal,
        }
    }

    pub fn status_code(&self) -> u16 {
        self.code().http()
    }
}
```

### 3.4 Index Operations

```rust
// src/indexes/mod.rs

use crate::{Error, MeilisearchLib};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexView {
    pub uid: String,
    pub primary_key: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexStats {
    pub number_of_documents: u64,
    pub is_indexing: bool,
    pub field_distribution: std::collections::BTreeMap<String, u64>,
}

impl MeilisearchLib {
    /// Create a new index.
    pub async fn create_index(
        &self,
        uid: impl Into<String>,
        primary_key: Option<impl Into<String>>,
    ) -> Result<TaskView, Error> {
        let task = self.scheduler.register(
            KindWithContent::IndexCreation {
                index_uid: uid.into(),
                primary_key: primary_key.map(Into::into),
            },
            None,
            false,
        )?;
        Ok(TaskView::from(task))
    }

    /// Get a single index by UID.
    pub async fn get_index(&self, uid: impl AsRef<str>) -> Result<IndexView, Error> {
        let uid = uid.as_ref();
        let rtxn = self.scheduler.read_txn()?;
        let index = self.scheduler.index(&rtxn, uid)
            .map_err(|_| Error::IndexNotFound(uid.to_string()))?;

        let index_rtxn = index.read_txn()?;

        Ok(IndexView {
            uid: uid.to_string(),
            primary_key: index.primary_key(&index_rtxn)?.map(String::from),
            created_at: index.created_at(&index_rtxn)?,
            updated_at: index.updated_at(&index_rtxn)?,
        })
    }

    /// Delete an index.
    pub async fn delete_index(&self, uid: impl Into<String>) -> Result<TaskView, Error> {
        let task = self.scheduler.register(
            KindWithContent::IndexDeletion { index_uid: uid.into() },
            None,
            false,
        )?;
        Ok(TaskView::from(task))
    }

    /// Get index statistics.
    pub async fn index_stats(&self, uid: impl AsRef<str>) -> Result<IndexStats, Error> {
        let uid = uid.as_ref();
        let stats = self.scheduler.index_stats(uid)?;
        Ok(IndexStats {
            number_of_documents: stats.number_of_documents,
            is_indexing: stats.is_indexing,
            field_distribution: stats.field_distribution,
        })
    }
}
```

### 3.5 Document Operations

```rust
// src/indexes/documents.rs

use crate::{Error, MeilisearchLib, TaskView};
use serde_json::Value;

impl MeilisearchLib {
    /// Add or update documents in an index.
    pub async fn add_documents(
        &self,
        uid: impl Into<String>,
        documents: Vec<Value>,
        primary_key: Option<impl Into<String>>,
    ) -> Result<TaskView, Error> {
        let uid = uid.into();
        let primary_key = primary_key.map(Into::into);

        // Serialize documents to NDJSON
        let content = documents
            .iter()
            .map(|d| serde_json::to_string(d))
            .collect::<Result<Vec<_>, _>>()?
            .join("\n");

        // Create content file for the task
        let (uuid, mut file) = self.scheduler.create_update_file(false)?;
        std::io::Write::write_all(&mut file, content.as_bytes())?;
        file.persist()?;

        let task = self.scheduler.register(
            KindWithContent::DocumentAdditionOrUpdate {
                index_uid: uid,
                primary_key,
                method: meilisearch_types::tasks::IndexDocumentsMethod::ReplaceDocuments,
                content_file: uuid,
                documents_count: documents.len() as u64,
                allow_index_creation: true,
            },
            None,
            false,
        )?;

        Ok(TaskView::from(task))
    }

    /// Delete a single document by ID.
    pub async fn delete_document(
        &self,
        uid: impl Into<String>,
        document_id: impl Into<String>,
    ) -> Result<TaskView, Error> {
        let task = self.scheduler.register(
            KindWithContent::DocumentDeletion {
                index_uid: uid.into(),
                documents_ids: vec![document_id.into()],
            },
            None,
            false,
        )?;
        Ok(TaskView::from(task))
    }

    /// Delete multiple documents by ID.
    pub async fn delete_documents_batch(
        &self,
        uid: impl Into<String>,
        document_ids: Vec<String>,
    ) -> Result<TaskView, Error> {
        let task = self.scheduler.register(
            KindWithContent::DocumentDeletion {
                index_uid: uid.into(),
                documents_ids: document_ids,
            },
            None,
            false,
        )?;
        Ok(TaskView::from(task))
    }

    /// Delete all documents from an index.
    pub async fn delete_all_documents(&self, uid: impl Into<String>) -> Result<TaskView, Error> {
        let task = self.scheduler.register(
            KindWithContent::DocumentClear { index_uid: uid.into() },
            None,
            false,
        )?;
        Ok(TaskView::from(task))
    }
}
```

### 3.6 Hybrid Search

```rust
// src/indexes/search.rs

use crate::{Error, MeilisearchLib};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Search query parameters (focused on hybrid search).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    /// Query string for keyword matching
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// Embedding vector for semantic matching
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vector: Option<Vec<f32>>,
    /// Hybrid search configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hybrid: Option<HybridQuery>,
    /// Filter expression
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Value>,
    /// Offset for pagination
    #[serde(default)]
    pub offset: usize,
    /// Maximum number of results
    #[serde(default = "default_limit")]
    pub limit: usize,
    /// Fields to return
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes_to_retrieve: Option<Vec<String>>,
}

fn default_limit() -> usize { 20 }

/// Hybrid search parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HybridQuery {
    /// Balance: 0.0 = pure keyword, 1.0 = pure semantic
    pub semantic_ratio: f32,
    /// Which embedder to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedder: Option<String>,
}

/// Search result.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub hits: Vec<Value>,
    pub estimated_total_hits: Option<u64>,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    pub processing_time_ms: u64,
    pub query: String,
}

impl MeilisearchLib {
    /// Execute a hybrid search query.
    pub async fn search(
        &self,
        uid: impl AsRef<str>,
        query: SearchQuery,
    ) -> Result<SearchResult, Error> {
        let uid = uid.as_ref();
        let start = std::time::Instant::now();

        let rtxn = self.scheduler.read_txn()?;
        let index = self.scheduler.index(&rtxn, uid)
            .map_err(|_| Error::IndexNotFound(uid.to_string()))?;

        // Build and execute search using milli
        let index_rtxn = index.read_txn()?;

        // Create milli search instance
        let mut search = index.search(&index_rtxn);

        // Set query string if provided
        if let Some(ref q) = query.q {
            search.query(q);
        }

        // Configure hybrid/semantic search if requested
        if let Some(ref hybrid) = query.hybrid {
            // Get the embedder configuration
            let embedder_name = hybrid.embedder.clone().unwrap_or_else(|| "default".to_string());
            let embedder_configs = index.embedding_configs().embedding_configs(&index_rtxn)?;
            let embedders = self.scheduler.embedders(uid.to_string(), embedder_configs)?;

            if let Some(runtime) = embedders.get(&embedder_name) {
                let embedder = runtime.embedder.clone();
                let quantized = runtime.is_quantized;

                // If vector provided, use it directly; otherwise embed the query
                let vector = if let Some(ref v) = query.vector {
                    v.clone()
                } else if let Some(ref q) = query.q {
                    // Embed the query text
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
                    embedder
                        .embed_search(milli::vector::SearchQuery::Text(q), Some(deadline))
                        .map_err(|e| Error::Internal(e.to_string()))?
                } else {
                    return Err(Error::Internal("Hybrid search requires query or vector".into()));
                };

                search.semantic(embedder_name, embedder, quantized, Some(vector), None);
            }
        }

        // Apply pagination
        search.offset(query.offset);
        search.limit(query.limit);

        // Apply filter if provided
        if let Some(ref filter) = query.filter {
            if let Some(filter_expr) = milli::Filter::from_json(filter)? {
                search.filter(filter_expr);
            }
        }

        // Apply attributes to retrieve
        if let Some(ref attrs) = query.attributes_to_retrieve {
            search.attributes_to_retrieve(attrs.clone());
        }

        // Execute the search
        let milli_result = if query.hybrid.is_some() {
            let semantic_ratio = query.hybrid.as_ref().map(|h| h.semantic_ratio).unwrap_or(0.5);
            let (result, _semantic_count) = search
                .execute_hybrid(semantic_ratio)
                .map_err(|e| Error::Internal(e.to_string()))?;
            result
        } else {
            search.execute().map_err(|e| Error::Internal(e.to_string()))?
        };

        // Format hits as JSON documents
        let fields_ids_map = index.fields_ids_map(&index_rtxn)?;
        let displayed_fields = index.displayed_fields(&index_rtxn)?;
        let attributes_to_retrieve = query.attributes_to_retrieve
            .as_ref()
            .map(|attrs| attrs.iter().map(String::as_str).collect::<Vec<_>>());

        let mut hits = Vec::with_capacity(milli_result.documents_ids.len());
        for doc_id in &milli_result.documents_ids {
            let obkv = index.documents(&index_rtxn, std::iter::once(*doc_id))?
                .into_iter()
                .next()
                .map(|(_, doc)| doc);

            if let Some(obkv) = obkv {
                let doc_json = milli::obkv_to_json(
                    &displayed_fields.unwrap_or_default(),
                    &fields_ids_map,
                    obkv,
                )?;
                hits.push(serde_json::to_value(doc_json)?);
            }
        }

        let processing_time_ms = start.elapsed().as_millis() as u64;

        Ok(SearchResult {
            hits,
            estimated_total_hits: Some(milli_result.candidates.len() as u64),
            offset: Some(query.offset),
            limit: Some(query.limit),
            processing_time_ms,
            query: query.q.unwrap_or_default(),
        })
    }
}
```

### 3.7 Settings Operations

```rust
// src/indexes/settings.rs

use crate::{Error, MeilisearchLib, TaskView};
use meilisearch_types::settings::Settings;

impl MeilisearchLib {
    /// Update index settings.
    pub async fn update_settings(
        &self,
        uid: impl Into<String>,
        settings: Settings<meilisearch_types::settings::Unchecked>,
    ) -> Result<TaskView, Error> {
        let task = self.scheduler.register(
            KindWithContent::SettingsUpdate {
                index_uid: uid.into(),
                new_settings: Box::new(settings),
                is_deletion: false,
                allow_index_creation: true,
            },
            None,
            false,
        )?;
        Ok(TaskView::from(task))
    }

    /// Get embedder configuration for an index.
    pub async fn get_embedders(
        &self,
        uid: impl AsRef<str>,
    ) -> Result<Option<serde_json::Value>, Error> {
        let uid = uid.as_ref();
        let rtxn = self.scheduler.read_txn()?;
        let index = self.scheduler.index(&rtxn, uid)
            .map_err(|_| Error::IndexNotFound(uid.to_string()))?;

        let index_rtxn = index.read_txn()?;
        let embedders = index.embedding_configs(&index_rtxn)?;

        // Convert to JSON Value
        Ok(Some(serde_json::to_value(embedders)?))
    }

    /// Update embedder configuration for an index.
    pub async fn update_embedders(
        &self,
        uid: impl Into<String>,
        embedders: serde_json::Value,
    ) -> Result<TaskView, Error> {
        // Build settings with only embedders field set
        let settings = Settings {
            embedders: meilisearch_types::settings::Setting::Set(
                serde_json::from_value(embedders)?
            ),
            ..Default::default()
        };

        self.update_settings(uid, settings).await
    }
}
```

### 3.8 Task Operations

```rust
// src/tasks.rs

use crate::{Error, MeilisearchLib};
use meilisearch_types::tasks::{Status, Kind, Task};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub uid: u32,
    pub index_uid: Option<String>,
    pub status: Status,
    #[serde(rename = "type")]
    pub kind: Kind,
    #[serde(with = "time::serde::rfc3339")]
    pub enqueued_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub started_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub finished_at: Option<OffsetDateTime>,
    pub error: Option<TaskError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskError {
    pub message: String,
    pub code: String,
}

impl From<Task> for TaskView {
    fn from(task: Task) -> Self {
        TaskView {
            uid: task.uid,
            index_uid: task.index_uid().map(String::from),
            status: task.status,
            kind: task.kind.as_kind(),
            enqueued_at: task.enqueued_at,
            started_at: task.started_at,
            finished_at: task.finished_at,
            error: task.error.map(|e| TaskError {
                message: e.message,
                code: e.code.to_string(),
            }),
        }
    }
}

impl MeilisearchLib {
    /// Get a single task by ID.
    pub async fn get_task(&self, task_id: u32) -> Result<TaskView, Error> {
        let rtxn = self.scheduler.read_txn()?;
        let task = self.scheduler.get_task(&rtxn, task_id)?
            .ok_or(Error::TaskNotFound(task_id))?;
        Ok(TaskView::from(task))
    }

    /// Wait for a task to complete.
    pub async fn wait_for_task(
        &self,
        task_id: u32,
        timeout: Option<Duration>,
    ) -> Result<TaskView, Error> {
        let start = std::time::Instant::now();
        let poll_interval = Duration::from_millis(50);

        loop {
            let task = self.get_task(task_id).await?;

            match task.status {
                Status::Succeeded | Status::Failed | Status::Canceled => {
                    return Ok(task);
                }
                Status::Enqueued | Status::Processing => {
                    if let Some(timeout) = timeout {
                        if start.elapsed() > timeout {
                            return Err(Error::TaskTimeout(task_id, timeout));
                        }
                    }
                    sleep(poll_interval).await;
                }
            }
        }
    }
}
```

## 4. Chat Integration

### 4.1 ChatConfig (Replaces Workspace Persistence)

```rust
// src/chat/config.rs

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// LLM provider type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ChatSource {
    OpenAi,
    Anthropic,
    AzureOpenAi,
    Mistral,
    VLlm,
}

/// Chat configuration (replaces workspace LMDB persistence).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatConfig {
    /// LLM provider
    pub source: ChatSource,
    /// API key for the provider
    pub api_key: String,
    /// Custom base URL (required for Azure, vLLM)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Model identifier
    pub model: String,
    /// Organization ID (OpenAI)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_id: Option<String>,
    /// Project ID (OpenAI)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// API version (Azure)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_version: Option<String>,
    /// Deployment ID (Azure)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment_id: Option<String>,
    /// Prompt configuration
    #[serde(default)]
    pub prompts: ChatPrompts,
    /// Per-index chat configuration
    #[serde(default)]
    pub index_configs: HashMap<String, ChatIndexConfig>,
}

/// Prompt templates for chat.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatPrompts {
    /// System prompt for the LLM
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    /// Description of search function capabilities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_description: Option<String>,
    /// Instructions for query parameter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_q_param: Option<String>,
    /// Instructions for filter parameter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_filter_param: Option<String>,
    /// Instructions for index selection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_index_uid_param: Option<String>,
}

/// Per-index chat configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatIndexConfig {
    /// Human-readable description of index contents
    pub description: String,
    /// Liquid template for rendering documents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Max bytes per document (default: 400)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<usize>,
    /// Search parameters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_params: Option<ChatSearchParams>,
}

/// Search parameters for chat context retrieval.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatSearchParams {
    /// Max documents to retrieve
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    /// Sort criteria
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<String>>,
    /// Matching strategy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matching_strategy: Option<String>,
    /// Semantic ratio for hybrid search (0.0-1.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_ratio: Option<f32>,
    /// Which embedder to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedder: Option<String>,
}

impl ChatConfig {
    /// Validate the configuration.
    pub fn validate(&self) -> Result<(), crate::Error> {
        match self.source {
            ChatSource::AzureOpenAi => {
                if self.base_url.is_none() || self.deployment_id.is_none() || self.api_version.is_none() {
                    return Err(crate::Error::Internal(
                        "Azure OpenAI requires base_url, deployment_id, and api_version".into()
                    ));
                }
            }
            ChatSource::VLlm => {
                if self.base_url.is_none() {
                    return Err(crate::Error::Internal("vLLM requires base_url".into()));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl MeilisearchLib {
    /// Set the chat configuration.
    pub fn set_chat_config(&self, config: ChatConfig) -> Result<(), Error> {
        config.validate()?;
        *self.chat_config.write().unwrap() = Some(config);
        Ok(())
    }

    /// Get the current chat configuration.
    pub fn get_chat_config(&self) -> Option<ChatConfig> {
        self.chat_config.read().unwrap().clone()
    }

    /// Clear the chat configuration.
    pub fn clear_chat_config(&self) {
        *self.chat_config.write().unwrap() = None;
    }

    /// Save chat configuration to a file.
    pub async fn save_chat_config(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let config = self.chat_config.read().unwrap();
        if let Some(ref cfg) = *config {
            let json = serde_json::to_string_pretty(cfg)?;
            tokio::fs::write(path, json).await?;
        }
        Ok(())
    }

    /// Load chat configuration from a file.
    pub async fn load_chat_config(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let json = tokio::fs::read_to_string(path).await?;
        let config: ChatConfig = serde_json::from_str(&json)?;
        config.validate()?;
        *self.chat_config.write().unwrap() = Some(config);
        Ok(())
    }
}
```

### 4.2 Chat Completions

```rust
// src/chat/completions.rs

use crate::{Error, MeilisearchLib, SearchQuery, HybridQuery};
use serde::{Deserialize, Serialize};
use tokio_stream::Stream;

/// Message role.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

/// Chat message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: Role::User, content: content.into(), tool_call_id: None }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: Role::Assistant, content: content.into(), tool_call_id: None }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self { role: Role::System, content: content.into(), tool_call_id: None }
    }
}

/// Chat completion request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    /// Conversation messages
    pub messages: Vec<Message>,
    /// Index to search for context
    pub index_uid: String,
    /// Whether to stream the response
    #[serde(default)]
    pub stream: bool,
}

/// Chat completion response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    /// Response content
    pub content: String,
    /// Sources used (document IDs)
    pub sources: Vec<String>,
    /// Token usage
    pub usage: Option<Usage>,
}

/// Token usage statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Streaming chat chunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChunk {
    /// Incremental content
    pub delta: String,
    /// Is this the final chunk?
    pub done: bool,
}

impl MeilisearchLib {
    /// Execute a chat completion (non-streaming).
    pub async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse, Error> {
        let config = self.get_chat_config()
            .ok_or(Error::ChatNotConfigured)?;

        // 1. Extract query from last user message
        let query = request.messages.iter()
            .rev()
            .find(|m| matches!(m.role, Role::User))
            .map(|m| m.content.clone())
            .unwrap_or_default();

        // 2. Get index-specific config
        let index_config = config.index_configs.get(&request.index_uid);

        // 3. Execute hybrid search for context
        let search_params = index_config
            .and_then(|c| c.search_params.as_ref());

        let search_query = SearchQuery {
            q: Some(query.clone()),
            hybrid: Some(HybridQuery {
                semantic_ratio: search_params
                    .and_then(|p| p.semantic_ratio)
                    .unwrap_or(0.5),
                embedder: search_params
                    .and_then(|p| p.embedder.clone()),
            }),
            limit: search_params
                .and_then(|p| p.limit)
                .unwrap_or(10),
            ..Default::default()
        };

        let search_results = self.search(&request.index_uid, search_query).await?;

        // 4. Format context from search results
        let context = format_context(&search_results.hits, index_config);
        let sources: Vec<String> = search_results.hits.iter()
            .filter_map(|h| h.get("id").and_then(|v| v.as_str()).map(String::from))
            .collect();

        // 5. Build LLM request with system prompt + context
        let system_prompt = config.prompts.system
            .unwrap_or_else(default_system_prompt);

        let full_prompt = format!("{}\n\nContext:\n{}", system_prompt, context);

        // 6. Call provider
        let response = match config.source {
            ChatSource::OpenAi => call_openai(&config, &full_prompt, &request.messages).await?,
            ChatSource::Anthropic => call_anthropic(&config, &full_prompt, &request.messages).await?,
            _ => return Err(Error::ChatProvider("Provider not implemented".into())),
        };

        Ok(ChatResponse {
            content: response.content,
            sources,
            usage: response.usage,
        })
    }

    /// Execute a streaming chat completion.
    pub async fn chat_completion_stream(
        &self,
        request: ChatRequest,
    ) -> Result<impl Stream<Item = Result<ChatChunk, Error>>, Error> {
        let config = self.get_chat_config()
            .ok_or(Error::ChatNotConfigured)?;

        // 1. Extract query from last user message
        let query = request.messages.iter()
            .rev()
            .find(|m| matches!(m.role, Role::User))
            .map(|m| m.content.clone())
            .unwrap_or_default();

        // 2. Get index-specific config and execute search for context
        let index_config = config.index_configs.get(&request.index_uid);
        let search_params = index_config.and_then(|c| c.search_params.as_ref());

        let search_query = SearchQuery {
            q: Some(query.clone()),
            hybrid: Some(HybridQuery {
                semantic_ratio: search_params
                    .and_then(|p| p.semantic_ratio)
                    .unwrap_or(0.5),
                embedder: search_params.and_then(|p| p.embedder.clone()),
            }),
            limit: search_params.and_then(|p| p.limit).unwrap_or(10),
            ..Default::default()
        };

        let search_results = self.search(&request.index_uid, search_query).await?;

        // 3. Format context from search results
        let context = format_context(&search_results.hits, index_config);

        // 4. Build system prompt with context
        let system_prompt = config.prompts.system
            .clone()
            .unwrap_or_else(default_system_prompt);
        let full_prompt = format!("{}\n\nContext:\n{}", system_prompt, context);

        // 5. Create provider-specific streaming request
        let http_client = reqwest::Client::new();

        let stream = match config.source {
            ChatSource::OpenAi => {
                stream_openai(&http_client, &config, &full_prompt, &request.messages).await?
            }
            ChatSource::Anthropic => {
                stream_anthropic(&http_client, &config, &full_prompt, &request.messages).await?
            }
            _ => return Err(Error::ChatProvider("Streaming not implemented for provider".into())),
        };

        Ok(stream)
    }
}

/// Stream responses from OpenAI API.
async fn stream_openai(
    client: &reqwest::Client,
    config: &ChatConfig,
    system: &str,
    messages: &[Message],
) -> Result<impl Stream<Item = Result<ChatChunk, Error>>, Error> {
    use futures::StreamExt;
    use reqwest_eventsource::{Event, EventSource};

    let base_url = config.base_url.clone()
        .unwrap_or_else(|| "https://api.openai.com/v1/".to_string());

    // Build messages array with system prompt
    let mut openai_messages: Vec<serde_json::Value> = vec![
        serde_json::json!({"role": "system", "content": system})
    ];
    for msg in messages {
        openai_messages.push(serde_json::json!({
            "role": match msg.role {
                Role::User => "user",
                Role::Assistant => "assistant",
                Role::System => "system",
                Role::Tool => "tool",
            },
            "content": msg.content
        }));
    }

    let request_body = serde_json::json!({
        "model": config.model,
        "messages": openai_messages,
        "stream": true
    });

    let mut request_builder = client
        .post(format!("{}chat/completions", base_url))
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json");

    if let Some(ref org_id) = config.org_id {
        request_builder = request_builder.header("OpenAI-Organization", org_id);
    }

    let event_source = EventSource::new(request_builder.json(&request_body))
        .map_err(|e| Error::ChatProvider(e.to_string()))?;

    // Transform SSE events into ChatChunk stream
    let stream = event_source.filter_map(|event| async move {
        match event {
            Ok(Event::Message(msg)) => {
                if msg.data == "[DONE]" {
                    return Some(Ok(ChatChunk { delta: String::new(), done: true }));
                }
                match serde_json::from_str::<serde_json::Value>(&msg.data) {
                    Ok(json) => {
                        let delta = json["choices"][0]["delta"]["content"]
                            .as_str()
                            .unwrap_or("")
                            .to_string();
                        let done = json["choices"][0]["finish_reason"].as_str().is_some();
                        Some(Ok(ChatChunk { delta, done }))
                    }
                    Err(e) => Some(Err(Error::ChatProvider(e.to_string()))),
                }
            }
            Ok(Event::Open) => None,
            Err(e) => Some(Err(Error::ChatProvider(e.to_string()))),
        }
    });

    Ok(stream)
}

/// Stream responses from Anthropic API.
async fn stream_anthropic(
    client: &reqwest::Client,
    config: &ChatConfig,
    system: &str,
    messages: &[Message],
) -> Result<impl Stream<Item = Result<ChatChunk, Error>>, Error> {
    use futures::StreamExt;
    use reqwest_eventsource::{Event, EventSource};

    let base_url = config.base_url.clone()
        .unwrap_or_else(|| "https://api.anthropic.com/v1/".to_string());
    let api_version = config.api_version.clone()
        .unwrap_or_else(|| "2023-06-01".to_string());

    // Build messages array (Anthropic format)
    let anthropic_messages: Vec<serde_json::Value> = messages
        .iter()
        .filter(|m| !matches!(m.role, Role::System))
        .map(|msg| {
            serde_json::json!({
                "role": match msg.role {
                    Role::User | Role::Tool => "user",
                    Role::Assistant => "assistant",
                    Role::System => unreachable!(),
                },
                "content": msg.content
            })
        })
        .collect();

    let request_body = serde_json::json!({
        "model": config.model,
        "max_tokens": 8192,
        "system": system,
        "messages": anthropic_messages,
        "stream": true
    });

    let request_builder = client
        .post(format!("{}messages", base_url))
        .header("x-api-key", &config.api_key)
        .header("anthropic-version", &api_version)
        .header("Content-Type", "application/json");

    let event_source = EventSource::new(request_builder.json(&request_body))
        .map_err(|e| Error::ChatProvider(e.to_string()))?;

    // Transform Anthropic SSE events into ChatChunk stream
    let stream = event_source.filter_map(|event| async move {
        match event {
            Ok(Event::Message(msg)) => {
                match serde_json::from_str::<serde_json::Value>(&msg.data) {
                    Ok(json) => {
                        let event_type = json["type"].as_str().unwrap_or("");
                        match event_type {
                            "content_block_delta" => {
                                let delta = json["delta"]["text"]
                                    .as_str()
                                    .unwrap_or("")
                                    .to_string();
                                Some(Ok(ChatChunk { delta, done: false }))
                            }
                            "message_stop" => {
                                Some(Ok(ChatChunk { delta: String::new(), done: true }))
                            }
                            "message_delta" => {
                                let stop_reason = json["delta"]["stop_reason"].as_str();
                                if stop_reason.is_some() {
                                    Some(Ok(ChatChunk { delta: String::new(), done: true }))
                                } else {
                                    None
                                }
                            }
                            "ping" | "message_start" | "content_block_start" | "content_block_stop" => None,
                            "error" => {
                                let msg = json["error"]["message"]
                                    .as_str()
                                    .unwrap_or("Unknown error")
                                    .to_string();
                                Some(Err(Error::ChatProvider(msg)))
                            }
                            _ => None,
                        }
                    }
                    Err(e) => Some(Err(Error::ChatProvider(e.to_string()))),
                }
            }
            Ok(Event::Open) => None,
            Err(e) => Some(Err(Error::ChatProvider(e.to_string()))),
        }
    });

    Ok(stream)
}

fn format_context(hits: &[serde_json::Value], config: Option<&ChatIndexConfig>) -> String {
    // Apply document template if configured, otherwise format as JSON
    hits.iter()
        .take(config.and_then(|c| c.search_params.as_ref().and_then(|p| p.limit)).unwrap_or(10))
        .map(|doc| {
            if let Some(template) = config.and_then(|c| c.template.as_ref()) {
                // Apply Liquid template
                apply_template(template, doc)
            } else {
                // Default: pretty-print JSON
                serde_json::to_string_pretty(doc).unwrap_or_default()
            }
        })
        .collect::<Vec<_>>()
        .join("\n---\n")
}

fn apply_template(template: &str, doc: &serde_json::Value) -> String {
    // Parse the Liquid template
    let parser = liquid::ParserBuilder::with_stdlib()
        .build()
        .expect("Failed to build Liquid parser");

    let compiled = match parser.parse(template) {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!("Failed to parse Liquid template: {}", e);
            return serde_json::to_string_pretty(doc).unwrap_or_default();
        }
    };

    // Convert JSON Value to Liquid Object
    let liquid_obj = match doc {
        serde_json::Value::Object(map) => {
            let mut globals = liquid::Object::new();
            for (key, value) in map {
                globals.insert(
                    key.clone().into(),
                    json_to_liquid_value(value),
                );
            }
            // Also provide 'doc' as the root document for templates that use {{ doc.field }}
            globals.insert("doc".into(), json_to_liquid_value(doc));

            // Provide 'fields' array for templates that iterate over fields
            let fields: Vec<liquid::model::Value> = map.iter()
                .map(|(name, value)| {
                    let mut field_obj = liquid::Object::new();
                    field_obj.insert("name".into(), liquid::model::Value::scalar(name.clone()));
                    field_obj.insert("value".into(), json_to_liquid_value(value));
                    field_obj.insert("is_searchable".into(), liquid::model::Value::scalar(true));
                    liquid::model::Value::Object(field_obj)
                })
                .collect();
            globals.insert("fields".into(), liquid::model::Value::Array(fields));

            globals
        }
        _ => {
            let mut globals = liquid::Object::new();
            globals.insert("doc".into(), json_to_liquid_value(doc));
            globals
        }
    };

    // Render the template
    match compiled.render(&liquid_obj) {
        Ok(rendered) => rendered,
        Err(e) => {
            tracing::warn!("Failed to render Liquid template: {}", e);
            serde_json::to_string_pretty(doc).unwrap_or_default()
        }
    }
}

/// Convert a JSON Value to a Liquid Value.
fn json_to_liquid_value(value: &serde_json::Value) -> liquid::model::Value {
    match value {
        serde_json::Value::Null => liquid::model::Value::Nil,
        serde_json::Value::Bool(b) => liquid::model::Value::scalar(*b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                liquid::model::Value::scalar(i)
            } else if let Some(f) = n.as_f64() {
                liquid::model::Value::scalar(f)
            } else {
                liquid::model::Value::Nil
            }
        }
        serde_json::Value::String(s) => liquid::model::Value::scalar(s.clone()),
        serde_json::Value::Array(arr) => {
            liquid::model::Value::Array(arr.iter().map(json_to_liquid_value).collect())
        }
        serde_json::Value::Object(map) => {
            let mut obj = liquid::Object::new();
            for (k, v) in map {
                obj.insert(k.clone().into(), json_to_liquid_value(v));
            }
            liquid::model::Value::Object(obj)
        }
    }
}

fn default_system_prompt() -> String {
    "You are a helpful assistant that answers questions based on the provided context.".into()
}

/// Internal response from provider calls.
struct ProviderResponse {
    content: String,
    usage: Option<Usage>,
}

async fn call_openai(
    config: &ChatConfig,
    system: &str,
    messages: &[Message],
) -> Result<ProviderResponse, Error> {
    let client = reqwest::Client::new();

    let base_url = config.base_url.clone()
        .unwrap_or_else(|| "https://api.openai.com/v1/".to_string());

    // Build messages array with system prompt first
    let mut openai_messages: Vec<serde_json::Value> = vec![
        serde_json::json!({
            "role": "system",
            "content": system
        })
    ];

    for msg in messages {
        let role = match msg.role {
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::System => "system",
            Role::Tool => "tool",
        };
        let mut msg_obj = serde_json::json!({
            "role": role,
            "content": msg.content
        });
        if let Some(ref tool_call_id) = msg.tool_call_id {
            msg_obj["tool_call_id"] = serde_json::Value::String(tool_call_id.clone());
        }
        openai_messages.push(msg_obj);
    }

    let request_body = serde_json::json!({
        "model": config.model,
        "messages": openai_messages
    });

    let mut request_builder = client
        .post(format!("{}chat/completions", base_url))
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json");

    // Add optional headers
    if let Some(ref org_id) = config.org_id {
        request_builder = request_builder.header("OpenAI-Organization", org_id);
    }
    if let Some(ref project_id) = config.project_id {
        request_builder = request_builder.header("OpenAI-Project", project_id);
    }

    let response = request_builder
        .json(&request_body)
        .send()
        .await
        .map_err(|e| Error::ChatProvider(format!("OpenAI request failed: {}", e)))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(Error::ChatProvider(format!(
            "OpenAI API error ({}): {}",
            status, body
        )));
    }

    let json: serde_json::Value = response
        .json()
        .await
        .map_err(|e| Error::ChatProvider(format!("Failed to parse OpenAI response: {}", e)))?;

    // Extract content from response
    let content = json["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();

    // Extract usage if present
    let usage = if let Some(usage_obj) = json.get("usage") {
        Some(Usage {
            prompt_tokens: usage_obj["prompt_tokens"].as_u64().unwrap_or(0) as u32,
            completion_tokens: usage_obj["completion_tokens"].as_u64().unwrap_or(0) as u32,
            total_tokens: usage_obj["total_tokens"].as_u64().unwrap_or(0) as u32,
        })
    } else {
        None
    };

    Ok(ProviderResponse { content, usage })
}

async fn call_anthropic(
    config: &ChatConfig,
    system: &str,
    messages: &[Message],
) -> Result<ProviderResponse, Error> {
    let client = reqwest::Client::new();

    let base_url = config.base_url.clone()
        .unwrap_or_else(|| "https://api.anthropic.com/v1/".to_string());
    let api_version = config.api_version.clone()
        .unwrap_or_else(|| "2023-06-01".to_string());

    // Build messages array in Anthropic format
    // Note: Anthropic handles system prompt separately
    let anthropic_messages: Vec<serde_json::Value> = messages
        .iter()
        .filter(|m| !matches!(m.role, Role::System))
        .map(|msg| {
            let role = match msg.role {
                Role::User => "user",
                Role::Assistant => "assistant",
                Role::Tool => "user", // Tool responses go as user messages with tool_result
                Role::System => unreachable!(),
            };

            // Handle tool messages specially
            if matches!(msg.role, Role::Tool) {
                if let Some(ref tool_call_id) = msg.tool_call_id {
                    return serde_json::json!({
                        "role": "user",
                        "content": [{
                            "type": "tool_result",
                            "tool_use_id": tool_call_id,
                            "content": msg.content
                        }]
                    });
                }
            }

            serde_json::json!({
                "role": role,
                "content": msg.content
            })
        })
        .collect();

    // Determine max_tokens based on model
    let max_tokens = if config.model.contains("claude-opus-4-5")
        || config.model.contains("claude-sonnet-4-5")
        || config.model.contains("claude-haiku-4-5")
    {
        32000
    } else if config.model.contains("claude-opus-4") {
        16000
    } else if config.model.contains("claude-sonnet-4")
        || config.model.contains("claude-3-7-sonnet")
    {
        32000
    } else if config.model.contains("claude-3-5") {
        8192
    } else {
        4096
    };

    let request_body = serde_json::json!({
        "model": config.model,
        "max_tokens": max_tokens,
        "system": system,
        "messages": anthropic_messages
    });

    let response = client
        .post(format!("{}messages", base_url))
        .header("x-api-key", &config.api_key)
        .header("anthropic-version", &api_version)
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| Error::ChatProvider(format!("Anthropic request failed: {}", e)))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();

        // Check for common error types and provide helpful messages
        if status.as_u16() == 401 {
            return Err(Error::ChatProvider(
                "Invalid or missing Anthropic API key. Please check your chat configuration.".into()
            ));
        }

        return Err(Error::ChatProvider(format!(
            "Anthropic API error ({}): {}",
            status, body
        )));
    }

    let json: serde_json::Value = response
        .json()
        .await
        .map_err(|e| Error::ChatProvider(format!("Failed to parse Anthropic response: {}", e)))?;

    // Extract content from response (Anthropic uses content array)
    let content = json["content"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .filter_map(|block| {
                    if block["type"].as_str() == Some("text") {
                        block["text"].as_str().map(String::from)
                    } else {
                        None
                    }
                })
                .next()
        })
        .unwrap_or_default();

    // Extract usage
    let usage = if let Some(usage_obj) = json.get("usage") {
        Some(Usage {
            prompt_tokens: usage_obj["input_tokens"].as_u64().unwrap_or(0) as u32,
            completion_tokens: usage_obj["output_tokens"].as_u64().unwrap_or(0) as u32,
            total_tokens: (usage_obj["input_tokens"].as_u64().unwrap_or(0)
                + usage_obj["output_tokens"].as_u64().unwrap_or(0)) as u32,
        })
    } else {
        None
    };

    Ok(ProviderResponse { content, usage })
}
```

### 4.3 Public API (lib.rs)

```rust
// src/lib.rs

//! # meilisearch-lib
//!
//! Embedded Meilisearch library for direct Rust integration with chat completions.

mod client;
mod config;
mod error;
mod indexes;
mod tasks;
mod chat;

// Re-exports
pub use client::{MeilisearchLib, Health};
pub use config::{Config, ConfigBuilder};
pub use error::Error;
pub use indexes::{IndexView, IndexStats};
pub use indexes::search::{SearchQuery, SearchResult, HybridQuery};
pub use tasks::{TaskView, TaskError};
pub use chat::config::{ChatConfig, ChatSource, ChatPrompts, ChatIndexConfig, ChatSearchParams};
pub use chat::completions::{ChatRequest, ChatResponse, ChatChunk, Message, Role, Usage};

// Re-export useful types from meilisearch_types
pub use meilisearch_types::tasks::{Status as TaskStatus, Kind as TaskKind};
pub use meilisearch_types::settings::Settings;
pub use meilisearch_types::features::RuntimeTogglableFeatures;

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
```

## 5. Implementation Notes

### 5.1 Key Differences from HTTP Server

| Aspect | HTTP Server | Embedded Library |
|--------|-------------|------------------|
| Authentication | API keys required | None (same process) |
| Chat State | LMDB workspace persistence | In-memory + optional file |
| Network | TCP port required | None |
| Serialization | JSON over HTTP | Direct Rust types |
| Streaming | SSE over HTTP | Rust Stream trait |

### 5.2 Provider Implementation Strategy

The chat providers (OpenAI, Anthropic) can be implemented by:
1. Copying relevant code from `routes/chats/openai.rs` and `routes/chats/anthropic.rs`
2. Removing actix-web dependencies
3. Using `reqwest` directly with the same HTTP client patterns
4. Returning Rust types instead of HTTP responses

### 5.3 Thread Safety

- `MeilisearchLib` uses `Arc<IndexScheduler>` for shared access
- `ChatConfig` uses `Arc<RwLock<Option<ChatConfig>>>` for safe mutation
- All public methods are `&self` (no mutable borrows)
- Instance is `Send + Sync` for cross-thread usage

## 6. Testing Strategy

### 6.1 Unit Tests

- Config validation
- Error code mapping
- Chat config serialization/deserialization
- Search query building

### 6.2 Integration Tests

- Full index lifecycle
- Document add/delete cycle
- Hybrid search with embedders
- Chat completion (mock provider)
- Concurrent operations

### 6.3 Manual Testing Checklist

- [ ] Create index → Add documents → Search → Delete
- [ ] Configure embedder → Hybrid search
- [ ] Set chat config → Execute chat completion
- [ ] Save/load chat config from file
- [ ] Streaming chat completion

## 7. API Sketch (Complete Example)

```rust
use meilisearch_lib::{
    MeilisearchLib, Config, SearchQuery, HybridQuery,
    ChatConfig, ChatSource, ChatPrompts, ChatIndexConfig,
    ChatRequest, Message, RuntimeTogglableFeatures,
};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), meilisearch_lib::Error> {
    // Initialize embedded instance
    let meili = MeilisearchLib::new(
        Config::builder()
            .db_path("/tmp/meilisearch-data")
            .build()?
    ).await?;

    // Enable vector store for hybrid search
    meili.set_features(RuntimeTogglableFeatures {
        vector_store: true,
        ..Default::default()
    });

    // Create index
    let task = meili.create_index("products", Some("id")).await?;
    meili.wait_for_task(task.uid, Some(Duration::from_secs(10))).await?;

    // Configure embedder
    let task = meili.update_embedders("products", serde_json::json!({
        "default": {
            "source": "openAi",
            "model": "text-embedding-3-small"
        }
    })).await?;
    meili.wait_for_task(task.uid, Some(Duration::from_secs(60))).await?;

    // Add documents
    let docs = vec![
        serde_json::json!({"id": "p1", "name": "Laptop", "description": "Powerful laptop"}),
        serde_json::json!({"id": "p2", "name": "Mouse", "description": "Wireless mouse"}),
    ];
    let task = meili.add_documents("products", docs, None).await?;
    meili.wait_for_task(task.uid, Some(Duration::from_secs(30))).await?;

    // Hybrid search
    let results = meili.search("products", SearchQuery {
        q: Some("computer accessories".into()),
        hybrid: Some(HybridQuery {
            semantic_ratio: 0.5,
            embedder: Some("default".into()),
        }),
        limit: 10,
        ..Default::default()
    }).await?;

    println!("Found {} products", results.hits.len());

    // Configure chat (in-memory)
    meili.set_chat_config(ChatConfig {
        source: ChatSource::Anthropic,
        api_key: std::env::var("ANTHROPIC_API_KEY").unwrap(),
        base_url: None,
        model: "claude-sonnet-4-20250514".into(),
        org_id: None,
        project_id: None,
        api_version: None,
        deployment_id: None,
        prompts: ChatPrompts {
            system: Some("You are a helpful product assistant.".into()),
            ..Default::default()
        },
        index_configs: [(
            "products".into(),
            ChatIndexConfig {
                description: "Product catalog with electronics".into(),
                template: Some("Product: {{name}} - {{description}}".into()),
                max_bytes: Some(400),
                search_params: None,
            }
        )].into(),
    })?;

    // Save config for later
    meili.save_chat_config("/tmp/chat-config.json").await?;

    // Chat completion
    let response = meili.chat_completion(ChatRequest {
        messages: vec![Message::user("What products do you have for a home office?")],
        index_uid: "products".into(),
        stream: false,
    }).await?;

    println!("Assistant: {}", response.content);
    println!("Sources: {:?}", response.sources);

    // Cleanup
    meili.shutdown().await?;

    Ok(())
}
```
