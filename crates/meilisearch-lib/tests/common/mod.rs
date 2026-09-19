use meilisearch_lib::{Meilisearch, MeilisearchOptions, Settings};
use serde_json::{json, Value};
use std::sync::Arc;
use tempfile::TempDir;

/// Test context that creates a temporary Meilisearch instance.
///
/// The LMDB environment and all index data are stored in a temporary directory
/// that is automatically cleaned up when the `TestContext` is dropped.
pub struct TestContext {
    pub meili: Meilisearch,
    _temp_dir: TempDir,
}

impl TestContext {
    /// Create a new test context with a fresh Meilisearch instance.
    pub fn new() -> Self {
        let temp_dir = TempDir::new().expect("failed to create temp dir");
        let options = MeilisearchOptions {
            db_path: temp_dir.path().to_path_buf(),
            max_index_size: 100 * 1024 * 1024, // 100 MB for tests
            max_task_db_size: 10 * 1024 * 1024, // 10 MB for tests
        };
        let meili = Meilisearch::new(options).expect("failed to create Meilisearch instance");
        Self {
            meili,
            _temp_dir: temp_dir,
        }
    }
}

/// Create a test index with sample movies and configure it for search.
///
/// Sets the primary key to "id" and adds 10 sample movie documents.
pub fn create_test_index(ctx: &TestContext, uid: &str) -> Arc<meilisearch_lib::Index> {
    let index = ctx
        .meili
        .create_index(uid, Some("id"))
        .expect("failed to create index");
    index
        .add_documents(sample_movies(), None)
        .expect("failed to add documents");
    index
}

#[allow(dead_code)] // Used by search_tests and document_tests but not all test binaries.
/// Create a test index pre-configured with filterable/sortable attributes.
pub fn create_configured_index(ctx: &TestContext, uid: &str) -> Arc<meilisearch_lib::Index> {
    let index = create_test_index(ctx, uid);
    let settings = Settings::new()
        .with_filterable_attributes(vec![
            "year".to_string(),
            "genres".to_string(),
            "rating".to_string(),
        ])
        .with_sortable_attributes(
            ["year".to_string(), "rating".to_string()]
                .into_iter()
                .collect(),
        );
    index
        .update_settings(&settings)
        .expect("failed to update settings");
    index
}

/// Returns 10 sample movie documents.
pub fn sample_movies() -> Vec<Value> {
    vec![
        json!({
            "id": 1,
            "title": "The Dark Knight",
            "genres": ["Action", "Crime", "Drama"],
            "year": 2008,
            "rating": 9.0
        }),
        json!({
            "id": 2,
            "title": "Inception",
            "genres": ["Action", "Adventure", "Sci-Fi"],
            "year": 2010,
            "rating": 8.8
        }),
        json!({
            "id": 3,
            "title": "The Shawshank Redemption",
            "genres": ["Drama"],
            "year": 1994,
            "rating": 9.3
        }),
        json!({
            "id": 4,
            "title": "Pulp Fiction",
            "genres": ["Crime", "Drama"],
            "year": 1994,
            "rating": 8.9
        }),
        json!({
            "id": 5,
            "title": "The Godfather",
            "genres": ["Crime", "Drama"],
            "year": 1972,
            "rating": 9.2
        }),
        json!({
            "id": 6,
            "title": "Forrest Gump",
            "genres": ["Drama", "Romance"],
            "year": 1994,
            "rating": 8.8
        }),
        json!({
            "id": 7,
            "title": "Interstellar",
            "genres": ["Adventure", "Drama", "Sci-Fi"],
            "year": 2014,
            "rating": 8.7
        }),
        json!({
            "id": 8,
            "title": "The Matrix",
            "genres": ["Action", "Sci-Fi"],
            "year": 1999,
            "rating": 8.7
        }),
        json!({
            "id": 9,
            "title": "Fight Club",
            "genres": ["Drama"],
            "year": 1999,
            "rating": 8.8
        }),
        json!({
            "id": 10,
            "title": "The Lord of the Rings",
            "genres": ["Action", "Adventure", "Drama"],
            "year": 2001,
            "rating": 8.9
        }),
    ]
}

#[allow(dead_code)] // Available for future test files.
/// Returns 5 sample book documents.
pub fn sample_books() -> Vec<Value> {
    vec![
        json!({
            "id": 1,
            "title": "To Kill a Mockingbird",
            "author": "Harper Lee",
            "year": 1960,
            "pages": 281
        }),
        json!({
            "id": 2,
            "title": "1984",
            "author": "George Orwell",
            "year": 1949,
            "pages": 328
        }),
        json!({
            "id": 3,
            "title": "The Great Gatsby",
            "author": "F. Scott Fitzgerald",
            "year": 1925,
            "pages": 180
        }),
        json!({
            "id": 4,
            "title": "One Hundred Years of Solitude",
            "author": "Gabriel Garcia Marquez",
            "year": 1967,
            "pages": 417
        }),
        json!({
            "id": 5,
            "title": "Brave New World",
            "author": "Aldous Huxley",
            "year": 1932,
            "pages": 311
        }),
    ]
}
