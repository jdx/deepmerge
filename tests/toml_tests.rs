#![cfg(feature = "toml")]

use deepmerge::{DeepMerge, deep_merge, DefaultPolicy, ComposedPolicy};
use deepmerge::policy::{MapMerge, SequenceMerge, StringMerge, BoolMerge, NumberMerge};
use toml::Value;

#[test]
fn test_toml_table_overlay() {
    let mut base: Value = toml::from_str(r#"
        name = "app"
        version = "1.0"
        
        [config]
        port = 8080
        host = "localhost"
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        version = "2.0"
        new_field = "value"
        
        [config]
        port = 9000
        ssl = true
    "#).unwrap();
    
    deep_merge(&mut base, update);
    
    assert_eq!(base["name"].as_str(), Some("app"));
    assert_eq!(base["version"].as_str(), Some("2.0"));
    assert_eq!(base["config"]["port"].as_integer(), Some(9000));
    assert_eq!(base["config"]["host"].as_str(), Some("localhost"));
    assert_eq!(base["config"]["ssl"].as_bool(), Some(true));
    assert_eq!(base["new_field"].as_str(), Some("value"));
}

#[test]
fn test_toml_array_append() {
    let mut base: Value = toml::from_str(r#"
        features = ["auth", "api"]
        tags = ["v1"]
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        features = ["metrics", "logging"]
        tags = ["stable"]
    "#).unwrap();
    
    deep_merge(&mut base, update);
    
    let features = base["features"].as_array().unwrap();
    assert_eq!(features.len(), 4);
    assert_eq!(features[0].as_str(), Some("auth"));
    assert_eq!(features[1].as_str(), Some("api"));
    assert_eq!(features[2].as_str(), Some("metrics"));
    assert_eq!(features[3].as_str(), Some("logging"));
    
    let tags = base["tags"].as_array().unwrap();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0].as_str(), Some("v1"));
    assert_eq!(tags[1].as_str(), Some("stable"));
}

#[test]
fn test_toml_array_union() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Union);
    
    let mut base: Value = toml::from_str(r#"
        items = [1, 2, 3, 2]
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        items = [3, 4, 5]
    "#).unwrap();
    
    base.merge_with_policy(update, &policy);
    
    let items = base["items"].as_array().unwrap();
    assert_eq!(items.len(), 6);
    // [1, 2, 3, 2, 4, 5] - 3 is not added again
    assert!(items.contains(&Value::Integer(4)));
    assert!(items.contains(&Value::Integer(5)));
}

#[test]
fn test_toml_string_concat() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::Concat);
    
    let mut base: Value = toml::from_str(r#"
        message = "Hello"
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        message = " World"
    "#).unwrap();
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["message"].as_str(), Some("Hello World"));
}

#[test]
fn test_toml_bool_false_wins() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_bool_merge(BoolMerge::FalseWins);
    
    let mut base: Value = toml::from_str(r#"
        enabled = true
        debug = false
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        enabled = false
        debug = true
    "#).unwrap();
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["enabled"].as_bool(), Some(false));
    assert_eq!(base["debug"].as_bool(), Some(false));
}

#[test]
fn test_toml_integer_sum() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_number_merge(NumberMerge::Sum);
    
    let mut base: Value = toml::from_str(r#"
        count = 10
        offset = 5
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        count = 15
        offset = 3
    "#).unwrap();
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["count"].as_integer(), Some(25));
    assert_eq!(base["offset"].as_integer(), Some(8));
}

#[test]
fn test_toml_float_min() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_number_merge(NumberMerge::Min);
    
    let mut base: Value = toml::from_str(r#"
        threshold = 10.5
        limit = 20.0
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        threshold = 5.5
        limit = 25.0
    "#).unwrap();
    
    base.merge_with_policy(update, &policy);
    
    assert_eq!(base["threshold"].as_float(), Some(5.5));
    assert_eq!(base["limit"].as_float(), Some(20.0));
}

#[test]
fn test_toml_mixed_numeric_types() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_number_merge(NumberMerge::Sum);
    
    let mut base: Value = toml::from_str(r#"
        value = 10
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        value = 5.5
    "#).unwrap();
    
    base.merge_with_policy(update, &policy);
    
    // Integer + Float = Float
    assert_eq!(base["value"].as_float(), Some(15.5));
}

#[test]
fn test_toml_datetime_scalar() {
    let mut base: Value = toml::from_str(r#"
        created = 1979-05-27T07:32:00Z
        updated = 1979-05-27T00:32:00-07:00
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        created = 2023-01-15T10:00:00Z
        updated = 2023-01-15T15:30:00Z
    "#).unwrap();
    
    // Datetime uses scalar action (Replace by default)
    deep_merge(&mut base, update);
    
    assert!(base["created"].as_datetime().is_some());
    assert!(base["updated"].as_datetime().is_some());
    // Check that datetime was replaced
    let created_str = base["created"].as_datetime().unwrap().to_string();
    assert!(created_str.contains("2023-01-15T10:00:00"));
}

#[test]
fn test_toml_nested_tables() {
    let mut base: Value = toml::from_str(r#"
        [database]
        host = "localhost"
        port = 5432
        
        [database.credentials]
        user = "admin"
        
        [server]
        name = "api-server"
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        [database]
        port = 3306
        pool_size = 10
        
        [database.credentials]
        password = "secret"
        
        [server]
        port = 8080
    "#).unwrap();
    
    deep_merge(&mut base, update);
    
    assert_eq!(base["database"]["host"].as_str(), Some("localhost"));
    assert_eq!(base["database"]["port"].as_integer(), Some(3306));
    assert_eq!(base["database"]["pool_size"].as_integer(), Some(10));
    assert_eq!(base["database"]["credentials"]["user"].as_str(), Some("admin"));
    assert_eq!(base["database"]["credentials"]["password"].as_str(), Some("secret"));
    assert_eq!(base["server"]["name"].as_str(), Some("api-server"));
    assert_eq!(base["server"]["port"].as_integer(), Some(8080));
}

#[test]
fn test_toml_array_of_tables() {
    let mut base: Value = toml::from_str(r#"
        [[servers]]
        name = "alpha"
        port = 8080
        
        [[servers]]
        name = "beta"
        port = 8081
    "#).unwrap();
    
    let update: Value = toml::from_str(r#"
        [[servers]]
        name = "gamma"
        port = 8082
    "#).unwrap();
    
    // Arrays append by default
    deep_merge(&mut base, update);
    
    let servers = base["servers"].as_array().unwrap();
    assert_eq!(servers.len(), 3);
    assert_eq!(servers[0]["name"].as_str(), Some("alpha"));
    assert_eq!(servers[1]["name"].as_str(), Some("beta"));
    assert_eq!(servers[2]["name"].as_str(), Some("gamma"));
}