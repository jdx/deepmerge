#![cfg(feature = "serde_json")]

use deepmerge::{DeepMerge, deep_merge, DefaultPolicy, ComposedPolicy};
use deepmerge::policy::{MapMerge, SequenceMerge, StringMerge, BoolMerge, NumberMerge};
use serde_json::{json, Value};

#[test]
fn test_json_object_overlay() {
    let mut base = json!({
        "name": "app",
        "version": "1.0",
        "config": {
            "port": 8080,
            "host": "localhost"
        }
    });
    
    let update = json!({
        "version": "2.0",
        "config": {
            "port": 9000,
            "ssl": true
        },
        "new_field": "value"
    });
    
    deep_merge(&mut base, update);
    
    assert_eq!(base["name"], "app");
    assert_eq!(base["version"], "2.0");
    assert_eq!(base["config"]["port"], 9000);
    assert_eq!(base["config"]["host"], "localhost");
    assert_eq!(base["config"]["ssl"], true);
    assert_eq!(base["new_field"], "value");
}

#[test]
fn test_json_array_append() {
    let mut base = json!({
        "features": ["auth", "api"],
        "tags": ["v1"]
    });
    
    let update = json!({
        "features": ["metrics", "logging"],
        "tags": ["stable"]
    });
    
    deep_merge(&mut base, update);
    
    assert_eq!(base["features"], json!(["auth", "api", "metrics", "logging"]));
    assert_eq!(base["tags"], json!(["v1", "stable"]));
}

#[test]
fn test_json_array_union() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Union);
    
    let mut base = json!({
        "items": [1, 2, 3, 2]
    });
    
    let update = json!({
        "items": [3, 4, 5]
    });
    
    base.merge_with_policy(update, &policy);
    
    // Union should add only new unique elements
    assert_eq!(base["items"], json!([1, 2, 3, 2, 4, 5]));
}

#[test]
fn test_json_array_intersect() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Intersect);
    
    let mut base = json!({
        "items": [1, 2, 3, 4]
    });
    
    let update = json!({
        "items": [2, 3, 5]
    });
    
    base.merge_with_policy(update, &policy);
    
    // Intersect should keep only common elements
    assert_eq!(base["items"], json!([2, 3]));
}

#[test]
fn test_json_string_concat() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::Concat);
    
    let mut base = json!({
        "message": "Hello"
    });
    
    let update = json!({
        "message": " World"
    });
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["message"], "Hello World");
}

#[test]
fn test_json_string_concat_with_separator() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::ConcatWithSep(", "));
    
    let mut base = json!({
        "tags": "web"
    });
    
    let update = json!({
        "tags": "api"
    });
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["tags"], "web, api");
}

#[test]
fn test_json_bool_true_wins() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_bool_merge(BoolMerge::TrueWins);
    
    let mut base = json!({
        "enabled": false,
        "active": true
    });
    
    let update = json!({
        "enabled": true,
        "active": false
    });
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["enabled"], true);
    assert_eq!(base["active"], true);
}

#[test]
fn test_json_number_sum() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_number_merge(NumberMerge::Sum);
    
    let mut base = json!({
        "count": 10,
        "score": 5.5
    });
    
    let update = json!({
        "count": 15,
        "score": 2.5
    });
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["count"], 25);
    assert_eq!(base["score"], 8.0);
}

#[test]
fn test_json_number_max() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_number_merge(NumberMerge::Max);
    
    let mut base = json!({
        "max_connections": 100,
        "timeout": 30.0
    });
    
    let update = json!({
        "max_connections": 200,
        "timeout": 20.0
    });
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["max_connections"], 200);
    assert_eq!(base["timeout"], 30.0);
}

#[test]
fn test_json_mixed_types_scalar_action() {
    let mut base = json!({
        "value": "string"
    });
    
    let update = json!({
        "value": 42
    });
    
    // Default scalar action is Replace
    deep_merge(&mut base, update);
    
    assert_eq!(base["value"], 42);
}

#[test]
fn test_json_null_handling() {
    let mut base = json!({
        "a": null,
        "b": "value",
        "c": 42
    });
    
    let update = json!({
        "a": "not null",
        "b": null,
        "c": null
    });
    
    deep_merge(&mut base, update);
    
    assert_eq!(base["a"], "not null");
    assert_eq!(base["b"], Value::Null);
    assert_eq!(base["c"], Value::Null);
}

#[test]
fn test_json_nested_merge() {
    let mut base = json!({
        "database": {
            "host": "localhost",
            "port": 5432,
            "credentials": {
                "user": "admin"
            }
        }
    });
    
    let update = json!({
        "database": {
            "port": 3306,
            "credentials": {
                "password": "secret"
            },
            "pool_size": 10
        }
    });
    
    deep_merge(&mut base, update);
    
    assert_eq!(base["database"]["host"], "localhost");
    assert_eq!(base["database"]["port"], 3306);
    assert_eq!(base["database"]["credentials"]["user"], "admin");
    assert_eq!(base["database"]["credentials"]["password"], "secret");
    assert_eq!(base["database"]["pool_size"], 10);
}

#[test]
fn test_json_map_policies() {
    // Test Left policy - keep only original
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_map_merge(MapMerge::Left);
    
    let mut base = json!({
        "a": 1,
        "b": 2
    });
    
    let update = json!({
        "b": 3,
        "c": 4
    });
    
    base.merge_with_policy(update.clone(), &policy);
    assert_eq!(base, json!({"a": 1, "b": 2}));
    
    // Test Right policy - replace entirely
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_map_merge(MapMerge::Right);
    
    let mut base = json!({
        "a": 1,
        "b": 2
    });
    
    base.merge_with_policy(update, &policy);
    assert_eq!(base, json!({"b": 3, "c": 4}));
}