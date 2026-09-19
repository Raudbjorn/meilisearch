mod common;

use common::TestContext;
use meilisearch_lib::{HitsInfo, MatchingStrategy, SearchQuery, Settings};
use serde_json::json;

#[test]
fn test_basic_search() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let query = SearchQuery::new("dark knight");
    let result = index.search(&query).expect("search failed");

    assert!(!result.hits.is_empty(), "expected at least one hit");
    // The Dark Knight should be the top result
    let top_title = result.hits[0].document["title"]
        .as_str()
        .expect("title should be a string");
    assert!(
        top_title.contains("Dark Knight"),
        "expected 'Dark Knight' in title, got: {top_title}"
    );
}

#[test]
fn test_search_with_filter() {
    let ctx = TestContext::new();
    let index = common::create_configured_index(&ctx, "movies");

    let query = SearchQuery::match_all()
        .with_limit(20)
        .with_filter(json!("year > 2000"));
    let result = index.search(&query).expect("search failed");

    // Movies after 2000: Inception (2010), Interstellar (2014), Lord of the Rings (2001), Dark Knight (2008)
    assert!(
        result.hits.len() >= 3,
        "expected at least 3 movies after 2000, got {}",
        result.hits.len()
    );

    for hit in &result.hits {
        let year = hit.document["year"]
            .as_i64()
            .expect("year should be a number");
        assert!(year > 2000, "expected year > 2000, got {year}");
    }
}

#[test]
fn test_search_with_sort() {
    let ctx = TestContext::new();
    let index = common::create_configured_index(&ctx, "movies");

    let query = SearchQuery::match_all()
        .with_sort(vec!["year:desc".to_string()])
        .with_limit(20);
    let result = index.search(&query).expect("search failed");

    assert!(!result.hits.is_empty());
    let years: Vec<i64> = result
        .hits
        .iter()
        .map(|h| h.document["year"].as_i64().unwrap())
        .collect();

    // Verify descending order
    for window in years.windows(2) {
        assert!(
            window[0] >= window[1],
            "expected descending year order: {} >= {}",
            window[0],
            window[1]
        );
    }
}

#[test]
fn test_search_with_facets() {
    let ctx = TestContext::new();
    let index = common::create_configured_index(&ctx, "movies");

    let query = SearchQuery::match_all()
        .with_limit(20)
        .with_facets(vec!["genres".to_string()]);
    let result = index.search(&query).expect("search failed");

    let facets = result
        .facet_distribution
        .as_ref()
        .expect("expected facet_distribution");
    assert!(
        facets.contains_key("genres"),
        "expected 'genres' in facet distribution"
    );
    let genre_facets = &facets["genres"];
    assert!(
        genre_facets.contains_key("Drama"),
        "expected 'Drama' in genre facets"
    );
    // Drama appears in many movies
    assert!(*genre_facets.get("Drama").unwrap() > 0);
}

#[test]
fn test_search_with_highlighting() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let query =
        SearchQuery::new("dark").with_attributes_to_highlight(vec!["title".to_string()]);
    let result = index.search(&query).expect("search failed");

    assert!(!result.hits.is_empty(), "expected at least one hit");
    let first_hit = &result.hits[0];
    let formatted = first_hit
        .formatted
        .as_ref()
        .expect("expected _formatted field");
    let formatted_title = formatted["title"]
        .as_str()
        .expect("formatted title should be string");
    // Highlighted text should contain the pre/post tags
    assert!(
        formatted_title.contains("<em>") && formatted_title.contains("</em>"),
        "expected highlight tags in formatted title, got: {formatted_title}"
    );
}

#[test]
fn test_search_page_pagination() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let query = SearchQuery::match_all()
        .with_page(1)
        .with_hits_per_page(3);
    let result = index.search(&query).expect("search failed");

    assert_eq!(result.hits.len(), 3);
    match &result.hits_info {
        HitsInfo::Pagination {
            hits_per_page,
            page,
            total_hits,
            total_pages,
        } => {
            assert_eq!(*hits_per_page, 3);
            assert_eq!(*page, 1);
            assert_eq!(*total_hits, 10);
            assert_eq!(*total_pages, 4); // ceil(10/3) = 4
        }
        other => panic!("expected Pagination hits_info, got: {other:?}"),
    }
}

#[test]
fn test_search_offset_pagination() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let query = SearchQuery::match_all().with_offset(2).with_limit(3);
    let result = index.search(&query).expect("search failed");

    assert_eq!(result.hits.len(), 3);
    match &result.hits_info {
        HitsInfo::OffsetLimit {
            limit,
            offset,
            estimated_total_hits,
        } => {
            assert_eq!(*limit, 3);
            assert_eq!(*offset, 2);
            assert_eq!(*estimated_total_hits, 10);
        }
        other => panic!("expected OffsetLimit hits_info, got: {other:?}"),
    }
}

#[test]
fn test_search_matching_strategy_all() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    // "dark knight" with strategy All should require both words
    let query = SearchQuery::new("dark knight")
        .with_matching_strategy(MatchingStrategy::All);
    let result = index.search(&query).expect("search failed");

    // With All strategy, only "The Dark Knight" should match
    for hit in &result.hits {
        let title = hit.document["title"]
            .as_str()
            .unwrap()
            .to_lowercase();
        assert!(
            title.contains("dark") && title.contains("knight"),
            "with All strategy, expected both 'dark' and 'knight' in title, got: {title}"
        );
    }
}

#[test]
fn test_search_empty_query() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let query = SearchQuery::match_all().with_limit(20);
    let result = index.search(&query).expect("search failed");

    // An empty query should return all documents (up to the limit)
    assert_eq!(result.hits.len(), 10);
}

#[test]
fn test_search_no_results() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let query = SearchQuery::new("xyzzy_nonexistent_gobbledygook");
    let result = index.search(&query).expect("search failed");

    assert!(
        result.hits.is_empty(),
        "expected no results for nonsense query, got {}",
        result.hits.len()
    );
}

#[test]
fn test_search_attributes_to_retrieve() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let query = SearchQuery::new("inception")
        .with_attributes_to_retrieve(vec!["title".to_string(), "year".to_string()]);
    let result = index.search(&query).expect("search failed");

    assert!(!result.hits.is_empty());
    let doc = &result.hits[0].document;
    let obj = doc.as_object().expect("doc should be object");
    assert!(obj.contains_key("title"));
    assert!(obj.contains_key("year"));
    // Other fields should NOT be present
    assert!(
        !obj.contains_key("genres"),
        "genres should not be returned"
    );
    assert!(
        !obj.contains_key("rating"),
        "rating should not be returned"
    );
}

#[test]
fn test_search_attributes_to_search_on() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    // Search for "Drama" but only in the title field (not genres).
    // None of our movie titles contain "Drama" as a word, so this should return no results.
    let query = SearchQuery::new("Drama")
        .with_attributes_to_search_on(vec!["title".to_string()]);
    let result = index.search(&query).expect("search failed");

    assert!(
        result.hits.is_empty(),
        "expected no results when searching 'Drama' only in title field, got {}",
        result.hits.len()
    );
}

#[test]
fn test_facet_search() {
    let ctx = TestContext::new();
    let index = common::create_configured_index(&ctx, "movies");

    let facet_query = meilisearch_lib::FacetSearchQuery {
        facet_name: "genres".to_string(),
        facet_query: Some("act".to_string()),
        ..Default::default()
    };

    let result = index
        .facet_search(&facet_query)
        .expect("facet search failed");

    // "act" should match "Action"
    let values: Vec<&str> = result.facet_hits.iter().map(|h| h.value.as_str()).collect();
    assert!(
        values.iter().any(|v| v.to_lowercase().starts_with("act")),
        "expected a facet hit starting with 'act', got: {values:?}"
    );
}

#[test]
fn test_search_distinct() {
    let ctx = TestContext::new();
    let index = common::create_configured_index(&ctx, "movies");

    // Set year as distinct attribute via settings
    let settings = Settings::new().with_distinct_attribute("year".to_string());
    index
        .update_settings(&settings)
        .expect("failed to update settings");

    let query = SearchQuery::match_all()
        .with_limit(20)
        .with_distinct("year".to_string());
    let result = index.search(&query).expect("search failed");

    // With distinct on year, we should get at most one hit per year
    let years: Vec<i64> = result
        .hits
        .iter()
        .map(|h| h.document["year"].as_i64().unwrap())
        .collect();
    let unique_years: std::collections::HashSet<i64> = years.iter().copied().collect();
    assert_eq!(
        years.len(),
        unique_years.len(),
        "expected distinct years, got duplicates: {years:?}"
    );
}

#[test]
fn test_search_crop() {
    let ctx = TestContext::new();
    // Use books for longer text content
    let index = ctx
        .meili
        .create_index("books", Some("id"))
        .expect("failed to create index");
    index
        .add_documents(
            vec![json!({
                "id": 1,
                "title": "Test Book",
                "description": "This is a long description about the dark mysterious ways of the world that goes on and on for many words to test cropping"
            })],
            None,
        )
        .expect("failed to add documents");

    let query = SearchQuery::new("dark")
        .with_attributes_to_crop(vec!["description".to_string()])
        .with_crop_length(5);
    let result = index.search(&query).expect("search failed");

    assert!(!result.hits.is_empty());
    let formatted = result.hits[0]
        .formatted
        .as_ref()
        .expect("expected _formatted");
    let cropped = formatted["description"]
        .as_str()
        .expect("cropped description should be a string");
    // Cropped text should be shorter than the original and contain the crop marker
    assert!(
        cropped.len() < 120,
        "expected cropped text to be shorter, got {} chars: {cropped}",
        cropped.len()
    );
}
