use deepmerge::{DeepMerge, DeepMergeDefault, DefaultPolicy, ComposedPolicy, MapMerge};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
struct Nested {
    value: i32,
    name: String,
}

impl<P: deepmerge::Policy> DeepMerge<P> for Nested {
    fn merge_with_policy(&mut self, other: Self, _policy: &P) {
        self.value += other.value; // Add values for testing
        if !other.name.is_empty() {
            self.name = other.name;
        }
    }
}

#[cfg(feature = "std")]
#[test]
fn test_hashmap_deep_merge() {
    let mut dst: HashMap<String, Nested> = HashMap::new();
    dst.insert("a".to_string(), Nested { value: 10, name: "original_a".to_string() });
    dst.insert("b".to_string(), Nested { value: 20, name: "original_b".to_string() });
    dst.insert("c".to_string(), Nested { value: 30, name: "original_c".to_string() });

    let mut src: HashMap<String, Nested> = HashMap::new();
    src.insert("b".to_string(), Nested { value: 5, name: "updated_b".to_string() }); // Should merge
    src.insert("d".to_string(), Nested { value: 40, name: "new_d".to_string() }); // Should insert

    // Default policy does overlay with deep merge
    dst.merge(src);

    // "a" preserved (not in src)
    assert_eq!(dst.get("a").unwrap().value, 10);
    assert_eq!(dst.get("a").unwrap().name, "original_a");

    // "b" deep merged (value added, name updated)
    assert_eq!(dst.get("b").unwrap().value, 25); // 20 + 5
    assert_eq!(dst.get("b").unwrap().name, "updated_b");

    // "c" preserved (not in src)
    assert_eq!(dst.get("c").unwrap().value, 30);
    assert_eq!(dst.get("c").unwrap().name, "original_c");

    // "d" inserted
    assert_eq!(dst.get("d").unwrap().value, 40);
    assert_eq!(dst.get("d").unwrap().name, "new_d");

    assert_eq!(dst.len(), 4);
}

#[cfg(feature = "indexmap")]
#[test]
fn test_indexmap_deep_merge() {
    use indexmap::IndexMap;

    let mut dst: IndexMap<String, Nested> = IndexMap::new();
    dst.insert("a".to_string(), Nested { value: 10, name: "original_a".to_string() });
    dst.insert("b".to_string(), Nested { value: 20, name: "original_b".to_string() });
    dst.insert("c".to_string(), Nested { value: 30, name: "original_c".to_string() });

    let mut src: IndexMap<String, Nested> = IndexMap::new();
    src.insert("b".to_string(), Nested { value: 5, name: "updated_b".to_string() }); // Should merge
    src.insert("d".to_string(), Nested { value: 40, name: "new_d".to_string() }); // Should insert

    // Default policy does overlay with deep merge
    dst.merge(src);

    // "a" preserved (not in src)
    assert_eq!(dst.get("a").unwrap().value, 10);
    assert_eq!(dst.get("a").unwrap().name, "original_a");

    // "b" deep merged (value added, name updated)
    assert_eq!(dst.get("b").unwrap().value, 25); // 20 + 5
    assert_eq!(dst.get("b").unwrap().name, "updated_b");

    // "c" preserved (not in src)
    assert_eq!(dst.get("c").unwrap().value, 30);
    assert_eq!(dst.get("c").unwrap().name, "original_c");

    // "d" inserted
    assert_eq!(dst.get("d").unwrap().value, 40);
    assert_eq!(dst.get("d").unwrap().name, "new_d");

    assert_eq!(dst.len(), 4);

    // Verify order preservation (IndexMap specific)
    let keys: Vec<_> = dst.keys().map(|k| k.as_str()).collect();
    assert_eq!(keys, vec!["a", "b", "c", "d"]);
}

#[cfg(feature = "std")]
#[test]
fn test_deep_merge_empty_maps() {
    let mut dst: HashMap<String, Nested> = HashMap::new();
    let src: HashMap<String, Nested> = HashMap::new();

    dst.merge(src);
    assert!(dst.is_empty());

    let mut dst: HashMap<String, Nested> = HashMap::new();
    dst.insert("a".to_string(), Nested { value: 1, name: "a".to_string() });
    let src: HashMap<String, Nested> = HashMap::new();

    dst.merge(src);
    assert_eq!(dst.len(), 1);
    assert_eq!(dst.get("a").unwrap().value, 1);
}

#[cfg(feature = "std")]
#[test]
fn test_deep_merge_with_empty_name() {
    let mut dst: HashMap<String, Nested> = HashMap::new();
    dst.insert("key".to_string(), Nested { value: 10, name: "original".to_string() });

    let mut src: HashMap<String, Nested> = HashMap::new();
    src.insert("key".to_string(), Nested { value: 5, name: String::new() }); // Empty name

    dst.merge(src);

    // Value merged but name preserved because src.name was empty
    assert_eq!(dst.get("key").unwrap().value, 15); // 10 + 5
    assert_eq!(dst.get("key").unwrap().name, "original");
}

#[cfg(feature = "std")]
#[test]
fn test_overlay_vs_union_map_merge() {
    // Test overlay (deep merges values) - default
    let mut dst: HashMap<String, Nested> = HashMap::new();
    dst.insert("key".to_string(), Nested { value: 10, name: "original".to_string() });

    let mut src: HashMap<String, Nested> = HashMap::new();
    src.insert("key".to_string(), Nested { value: 5, name: "new".to_string() });

    dst.merge(src);
    assert_eq!(dst.get("key").unwrap().value, 15); // Deep merged (10 + 5)
    assert_eq!(dst.get("key").unwrap().name, "new");

    // Test union (overwrites values)
    let mut policy = ComposedPolicy::new(DefaultPolicy);
    policy.map_merge = Some(MapMerge::Union);
    
    let mut dst: HashMap<String, Nested> = HashMap::new();
    dst.insert("key".to_string(), Nested { value: 10, name: "original".to_string() });

    let mut src: HashMap<String, Nested> = HashMap::new();
    src.insert("key".to_string(), Nested { value: 5, name: "new".to_string() });

    dst.merge_with_policy(src, &policy);
    assert_eq!(dst.get("key").unwrap().value, 5); // Completely replaced
    assert_eq!(dst.get("key").unwrap().name, "new");
}