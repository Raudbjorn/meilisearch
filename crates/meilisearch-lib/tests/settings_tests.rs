mod common;

use common::TestContext;
use meilisearch_lib::Settings;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn test_get_default_settings() {
    let ctx = TestContext::new();
    let index = ctx
        .meili
        .create_index("test", Some("id"))
        .expect("failed to create index");

    let settings = index.get_settings().expect("failed to get settings");

    // Default ranking rules should be present
    let rules = settings.ranking_rules.expect("ranking_rules should be set");
    assert!(!rules.is_empty(), "default ranking rules should not be empty");

    // Default: filterable and sortable should be empty sets
    let filterable = settings
        .filterable_attributes
        .expect("filterable should be set");
    assert!(filterable.is_empty());

    let sortable = settings
        .sortable_attributes
        .expect("sortable should be set");
    assert!(sortable.is_empty());

    // Typo tolerance should be enabled by default
    let typo = settings.typo_tolerance.expect("typo_tolerance should be set");
    assert_eq!(typo.enabled, Some(true));
}

#[test]
fn test_update_settings_bulk() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    let settings = Settings::new()
        .with_searchable_attributes(vec!["title".to_string()])
        .with_filterable_attributes(vec!["year".to_string(), "genres".to_string()])
        .with_sortable_attributes(
            ["year".to_string(), "rating".to_string()]
                .into_iter()
                .collect(),
        )
        .with_stop_words(["the".to_string(), "a".to_string()].into_iter().collect());

    index
        .update_settings(&settings)
        .expect("failed to update settings");

    let got = index.get_settings().expect("failed to get settings");

    assert_eq!(
        got.searchable_attributes,
        Some(vec!["title".to_string()])
    );

    let mut filterable = got.filterable_attributes.expect("filterable should be set");
    filterable.sort();
    assert_eq!(filterable, vec!["genres".to_string(), "year".to_string()]);

    let expected_sortable: BTreeSet<String> =
        ["year".to_string(), "rating".to_string()].into_iter().collect();
    assert_eq!(got.sortable_attributes, Some(expected_sortable));

    let stop = got.stop_words.expect("stop_words should be set");
    assert!(stop.contains("the"));
    assert!(stop.contains("a"));
}

#[test]
fn test_reset_settings() {
    let ctx = TestContext::new();
    let index = ctx
        .meili
        .create_index("test", Some("id"))
        .expect("failed to create index");

    // Set some custom settings
    let settings = Settings::new()
        .with_filterable_attributes(vec!["year".to_string()])
        .with_stop_words(["the".to_string()].into_iter().collect());
    index
        .update_settings(&settings)
        .expect("failed to update settings");

    // Verify they were set
    let got = index.get_settings().expect("failed to get settings");
    assert!(!got.filterable_attributes.as_ref().unwrap().is_empty());
    assert!(got.stop_words.is_some());

    // Reset all settings
    index.reset_settings().expect("failed to reset settings");

    let after = index.get_settings().expect("failed to get settings after reset");
    let filterable = after
        .filterable_attributes
        .expect("filterable should be set");
    assert!(
        filterable.is_empty(),
        "filterable should be empty after reset"
    );
    // Stop words should be None or empty after reset
    assert!(
        after.stop_words.is_none()
            || after.stop_words.as_ref().unwrap().is_empty(),
        "stop_words should be empty after reset"
    );
}

#[test]
fn test_individual_searchable_attributes() {
    let ctx = TestContext::new();
    let index = common::create_test_index(&ctx, "movies");

    // Update: restrict searchable to only title
    index
        .update_searchable_attributes(vec!["title".to_string()])
        .expect("failed to update searchable");

    let got = index
        .get_searchable_attributes()
        .expect("failed to get searchable");
    assert_eq!(got, Some(vec!["title".to_string()]));

    // Reset
    index
        .reset_searchable_attributes()
        .expect("failed to reset searchable");
    let after = index
        .get_searchable_attributes()
        .expect("failed to get searchable after reset");
    // After reset, milli returns all fields as searchable (wildcard)
    assert!(after.is_some());
    // Should have more than 1 field after reset (all fields become searchable)
    let fields = after.unwrap();
    assert!(
        fields.len() > 1,
        "expected multiple searchable fields after reset, got: {fields:?}"
    );
}

#[test]
fn test_individual_filterable_attributes() {
    let ctx = TestContext::new();
    let index = ctx
        .meili
        .create_index("test", Some("id"))
        .expect("failed to create index");

    // Update
    index
        .update_filterable_attributes(vec!["year".to_string(), "genre".to_string()])
        .expect("failed to update filterable");

    let got = index
        .get_filterable_attributes()
        .expect("failed to get filterable");
    let mut expected = vec!["genre".to_string(), "year".to_string()];
    expected.sort();
    let mut got_sorted = got.unwrap();
    got_sorted.sort();
    assert_eq!(got_sorted, expected);

    // Reset
    index
        .reset_filterable_attributes()
        .expect("failed to reset filterable");
    let after = index
        .get_filterable_attributes()
        .expect("failed to get filterable after reset");
    assert!(after.unwrap().is_empty());
}

#[test]
fn test_individual_sortable_attributes() {
    let ctx = TestContext::new();
    let index = ctx
        .meili
        .create_index("test", Some("id"))
        .expect("failed to create index");

    let attrs: BTreeSet<String> = ["price".to_string(), "date".to_string()]
        .into_iter()
        .collect();

    index
        .update_sortable_attributes(attrs.clone())
        .expect("failed to update sortable");

    let got = index
        .get_sortable_attributes()
        .expect("failed to get sortable");
    assert_eq!(got, Some(attrs));

    // Reset
    index
        .reset_sortable_attributes()
        .expect("failed to reset sortable");
    let after = index
        .get_sortable_attributes()
        .expect("failed to get sortable after reset");
    assert!(after.unwrap().is_empty());
}

#[test]
fn test_individual_stop_words() {
    let ctx = TestContext::new();
    let index = ctx
        .meili
        .create_index("test", Some("id"))
        .expect("failed to create index");

    let words: BTreeSet<String> = ["the".to_string(), "a".to_string(), "an".to_string()]
        .into_iter()
        .collect();

    index
        .update_stop_words(words.clone())
        .expect("failed to update stop words");

    let got = index.get_stop_words().expect("failed to get stop words");
    assert_eq!(got, Some(words));

    // Reset
    index
        .reset_stop_words()
        .expect("failed to reset stop words");
    let after = index
        .get_stop_words()
        .expect("failed to get stop words after reset");
    assert!(
        after.is_none() || after.unwrap().is_empty(),
        "stop words should be empty after reset"
    );
}

#[test]
fn test_individual_synonyms() {
    let ctx = TestContext::new();
    let index = ctx
        .meili
        .create_index("test", Some("id"))
        .expect("failed to create index");

    let mut synonyms = BTreeMap::new();
    synonyms.insert(
        "car".to_string(),
        vec!["automobile".to_string(), "vehicle".to_string()],
    );
    synonyms.insert(
        "phone".to_string(),
        vec!["telephone".to_string(), "mobile".to_string()],
    );

    index
        .update_synonyms(synonyms.clone())
        .expect("failed to update synonyms");

    let got = index.get_synonyms().expect("failed to get synonyms");
    let got = got.expect("synonyms should be set");
    assert!(got.contains_key("car"));
    assert!(got.contains_key("phone"));

    // Reset
    index.reset_synonyms().expect("failed to reset synonyms");
    let after = index
        .get_synonyms()
        .expect("failed to get synonyms after reset");
    assert!(
        after.is_none() || after.unwrap().is_empty(),
        "synonyms should be empty after reset"
    );
}
