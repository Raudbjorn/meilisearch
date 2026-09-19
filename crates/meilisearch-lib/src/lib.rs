//! Embedded Meilisearch library for Rust applications.
//!
//! `meilisearch-lib` provides an SDK-style interface for creating, managing, and
//! searching Meilisearch indexes directly within a Rust process -- no separate
//! server required. It wraps the [`milli`] engine and exposes types that mirror
//! the Meilisearch HTTP API (camelCase JSON serialization included).
//!
//! # Quick start
//!
//! ```no_run
//! use meilisearch_lib::{Meilisearch, MeilisearchOptions, SearchQuery, Settings};
//!
//! // Open (or create) a database on disk
//! let meili = Meilisearch::new(MeilisearchOptions::default())?;
//!
//! // Create an index with a primary key
//! let index = meili.create_index("movies", Some("id"))?;
//!
//! // Configure index settings
//! let settings = Settings::new()
//!     .with_searchable_attributes(vec!["title".into(), "overview".into()])
//!     .with_filterable_attributes(vec!["genre".into(), "year".into()]);
//! index.update_settings(&settings)?;
//!
//! // Add documents
//! let docs = vec![serde_json::json!({
//!     "id": 1,
//!     "title": "Interstellar",
//!     "overview": "A team of explorers travel through a wormhole in space.",
//!     "genre": "Sci-Fi",
//!     "year": 2014
//! })];
//! index.add_documents(docs, None)?;
//!
//! // Search
//! let result = index.search(&SearchQuery::new("wormhole"))?;
//! # Ok::<(), meilisearch_lib::Error>(())
//! ```
//!
//! # Modules
//!
//! | Module | Purpose |
//! |--------|---------|
//! | [`meilisearch`] | Top-level engine handle (`Meilisearch`) for managing indexes |
//! | [`index`] | Per-index operations: documents, search, settings |
//! | [`search`] | Query and result types (`SearchQuery`, `SearchResult`, etc.) |
//! | [`settings`] | Index configuration (`Settings`, `EmbedderSettings`, etc.) |
//! | [`error`] | Error and `Result` types |
//! | [`options`] | Engine configuration (`MeilisearchOptions`) |
//! | [`preprocessing`] | Query preprocessing pipeline (typo correction, synonyms) |
//! | [`rag`] | Retrieval-augmented generation pipeline |
//! | [`vector`] | External vector store abstraction |

pub mod error;
pub mod index;
pub mod meilisearch;
pub mod options;
pub mod preprocessing;
pub mod rag;
pub mod search;
pub mod settings;
pub mod vector;

pub use error::{Error, Result};
pub use index::{DocumentsResult, Index};
pub use meilisearch::{
    DumpInfo, ExperimentalFeatures, GlobalStats, HealthStatus, IndexInfo, IndexStats, Meilisearch,
    VersionInfo,
};
pub use options::MeilisearchOptions;
pub use preprocessing::{
    build_default_ttrpg_synonyms, CorrectionRecord, ExpandedQuery, ExpansionInfo, PipelineConfig,
    PreprocessingResult, ProcessedQuery, QueryPipeline, QueryPipelineBuilder, SynonymConfig,
    SynonymMap, SynonymType, TypoConfig, TypoCorrector,
};
pub use search::{
    ComputedFacets, FacetHit, FacetSearchQuery, FacetSearchResult, FacetStats,
    FederatedMultiSearchQuery, FederatedSearchResult, Federation, FederationOptions,
    GetDocumentsOptions, HitsInfo, HybridQuery, HybridSearchQuery, HybridSearchResult,
    MatchBounds, MatchingStrategy, MergeFacets, MultiSearchQuery, MultiSearchResult,
    SearchHit, SearchQuery, SearchResult, SearchResultWithIndex, SimilarQuery, SimilarResult,
};
pub use settings::{
    EmbedderSettings, EmbedderSource, FacetValuesSort, FacetingSettings, LocalizedAttributeRule,
    MinWordSizeForTypos, PaginationSettings, ProximityPrecision, Settings, TypoToleranceSettings,
};
pub use vector::{NoOpVectorStore, VectorStore};

#[cfg(feature = "surrealdb")]
pub use vector::{SurrealDbVectorStore, SurrealDbVectorStoreConfig};

// Re-export key RAG types at the crate root for convenience
pub use rag::{
    Embedder, Generator, RagPipeline, RagPipelineBuilder, RagResponse, Reranker,
    RetrievalQuery, RetrievalResult, Retriever, SearchType,
};
// Alias to avoid conflict with preprocessing::PipelineConfig
pub use rag::PipelineConfig as RagPipelineConfig;
