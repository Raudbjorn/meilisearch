mod common;

use common::TestContext;
use serde_json::json;

#[test]
fn test_add_documents() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");
    let count = index.document_count().expect("failed to get count");
    assert_eq!(count, 10);
}

#[test]
fn test_get_document() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");
    let doc = index
        .get_document("1")
        .expect("failed to get document");
    assert!(doc.is_some());
    let doc = doc.unwrap();
    assert_eq!(doc["title"], "The Dark Knight");
}

#[test]
fn test_get_documents() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");
    let result = index.get_documents(0, 5).expect("failed to get documents");
    assert_eq!(result.documents.len(), 5);
    assert_eq!(result.total, 10);
    assert_eq!(result.offset, 0);
    assert_eq!(result.limit, 5);

    let result2 = index.get_documents(5, 5).expect("failed to get page 2");
    assert_eq!(result2.documents.len(), 5);
    assert_eq!(result2.offset, 5);
}

#[test]
fn test_update_documents_partial() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    // Update only the rating of document 1
    let updates = vec![json!({
        "id": 1,
        "rating": 9.5
    })];
    index
        .update_documents(updates, None)
        .expect("failed to update documents");

    let doc = index
        .get_document("1")
        .expect("failed to get document")
        .expect("document not found");

    // The rating should be updated
    assert_eq!(doc["rating"], 9.5);
    // The title should still be present (not wiped out by partial update)
    assert_eq!(doc["title"], "The Dark Knight");
}

#[test]
fn test_delete_document() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let deleted = index.delete_document("1").expect("failed to delete");
    assert!(deleted);

    let doc = index.get_document("1").expect("failed to get document");
    assert!(doc.is_none());

    let count = index.document_count().expect("failed to get count");
    assert_eq!(count, 9);
}

#[test]
fn test_delete_documents_batch() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let deleted = index
        .delete_documents(vec!["1".to_string(), "2".to_string(), "3".to_string()])
        .expect("failed to delete batch");
    assert_eq!(deleted, 3);

    let count = index.document_count().expect("failed to get count");
    assert_eq!(count, 7);
}

#[test]
fn test_delete_by_filter() {
    let ctx = TestContext::new();
    let index = common::create_configured_index(&ctx, "movies");

    // Delete all movies from 1994 (there are 3: Shawshank, Pulp Fiction, Forrest Gump)
    let deleted = index
        .delete_by_filter("year = 1994")
        .expect("failed to delete by filter");
    assert_eq!(deleted, 3);

    let count = index.document_count().expect("failed to get count");
    assert_eq!(count, 7);
}

#[test]
fn test_clear_documents() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");
    assert_eq!(index.document_count().unwrap(), 10);

    let cleared = index.clear().expect("failed to clear");
    assert_eq!(cleared, 10);
    assert_eq!(index.document_count().unwrap(), 0);
}

#[test]
fn test_document_not_found() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");
    let doc = index
        .get_document("99999")
        .expect("failed to query document");
    assert!(doc.is_none(), "Expected None for nonexistent document");
}

#[test]
fn test_get_documents_with_options() {
    let ctx = TestContext::new();
    let index = common::create_configured_index(&ctx, "movies");

    let options = meilisearch_lib::GetDocumentsOptions {
        offset: 0,
        limit: 5,
        fields: Some(vec!["id".to_string(), "title".to_string()]),
        retrieve_vectors: false,
        filter: None,
        ids: None,
        sort: None,
    };

    let result = index
        .get_documents_with_options(&options)
        .expect("failed to get documents with options");
    assert_eq!(result.documents.len(), 5);

    // Verify only requested fields are returned
    for doc in &result.documents {
        let obj = doc.as_object().expect("doc should be object");
        assert!(obj.contains_key("id"), "missing 'id' field");
        assert!(obj.contains_key("title"), "missing 'title' field");
        // Other fields (genres, year, rating) should NOT be present
        assert!(!obj.contains_key("genres"), "unexpected 'genres' field");
        assert!(!obj.contains_key("year"), "unexpected 'year' field");
        assert!(!obj.contains_key("rating"), "unexpected 'rating' field");
    }
}
