mod common;

use common::TestContext;

#[test]
fn test_create_index() {
    let ctx = TestContext::new();
    let index = ctx.meili.create_index("movies", None);
    assert!(index.is_ok());
    assert!(ctx.meili.index_exists("movies"));
}

#[test]
fn test_create_index_with_primary_key() {
    let ctx = TestContext::new();
    let index = ctx
        .meili
        .create_index("movies", Some("movie_id"))
        .expect("failed to create index");
    let pk = index.primary_key().expect("failed to get pk");
    assert_eq!(pk, Some("movie_id".to_string()));
}

#[test]
fn test_get_index() {
    let ctx = TestContext::new();
    ctx.meili
        .create_index("movies", None)
        .expect("failed to create index");
    let index = ctx.meili.get_index("movies");
    assert!(index.is_ok());
}

#[test]
fn test_index_not_found() {
    let ctx = TestContext::new();
    let result = ctx.meili.get_index("nonexistent");
    assert!(result.is_err());
    match result {
        Err(meilisearch_lib::Error::IndexNotFound(_)) => {} // expected
        Err(other) => panic!("Expected IndexNotFound, got: {other:?}"),
        Ok(_) => panic!("Expected error, got Ok"),
    }
}

#[test]
fn test_delete_index() {
    let ctx = TestContext::new();
    ctx.meili
        .create_index("movies", None)
        .expect("failed to create index");
    assert!(ctx.meili.index_exists("movies"));

    // Drop the Arc so delete_index won't fail with IndexInUse
    drop(ctx.meili.get_index("movies"));

    ctx.meili
        .delete_index("movies")
        .expect("failed to delete index");
    assert!(!ctx.meili.index_exists("movies"));
}

#[test]
fn test_list_indexes() {
    let ctx = TestContext::new();
    ctx.meili
        .create_index("alpha", None)
        .expect("failed to create alpha");
    ctx.meili
        .create_index("beta", None)
        .expect("failed to create beta");
    ctx.meili
        .create_index("gamma", None)
        .expect("failed to create gamma");

    let uids = ctx.meili.list_indexes().expect("failed to list indexes");
    assert_eq!(uids.len(), 3);
    assert!(uids.contains(&"alpha".to_string()));
    assert!(uids.contains(&"beta".to_string()));
    assert!(uids.contains(&"gamma".to_string()));
}

#[test]
fn test_list_indexes_with_pagination() {
    let ctx = TestContext::new();
    for name in &["aaa", "bbb", "ccc", "ddd", "eee"] {
        ctx.meili
            .create_index(name, None)
            .expect("failed to create index");
    }

    let (page1, total) = ctx
        .meili
        .list_indexes_with_pagination(0, 2)
        .expect("failed to list indexes page 1");
    assert_eq!(total, 5);
    assert_eq!(page1.len(), 2);

    let (page2, _) = ctx
        .meili
        .list_indexes_with_pagination(2, 2)
        .expect("failed to list indexes page 2");
    assert_eq!(page2.len(), 2);

    let (page3, _) = ctx
        .meili
        .list_indexes_with_pagination(4, 2)
        .expect("failed to list indexes page 3");
    assert_eq!(page3.len(), 1);
}

#[test]
fn test_index_stats() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let stats = ctx
        .meili
        .index_stats("movies")
        .expect("failed to get stats");
    assert_eq!(stats.number_of_documents, 10);
    assert!(stats.field_distribution.contains_key("title"));
    assert_eq!(stats.primary_key, Some("id".to_string()));

    // Avoid IndexInUse on cleanup
    drop(index);
}

#[test]
fn test_health() {
    let ctx = TestContext::new();
    let health = ctx.meili.health();
    assert_eq!(health.status, "available");
}

#[test]
fn test_version() {
    let ctx = TestContext::new();
    let version = ctx.meili.version();
    assert!(!version.pkg_version.is_empty());
    assert_eq!(version.commit_sha, "embedded");
}
