use deepmerge::DeepMergeDefault;
use deepmerge::DeepMerge;
use std::collections::HashMap;

#[cfg(feature = "alloc")]
#[test]
fn test_vec_append_stable_order() {
    let mut dst = vec!["a", "b", "c"];
    let src = vec!["d", "e"];
    dst.merge(src); // Uses append by default in new policy system
    assert_eq!(dst, vec!["a", "b", "c", "d", "e"]);
    
    // Test with explicit policy
    let mut dst = vec!["a", "b", "c"];
    let src = vec!["d", "e"];
    dst.merge_with_policy(src, &deepmerge::DefaultPolicy);
    assert_eq!(dst, vec!["a", "b", "c", "d", "e"]);
}

#[cfg(feature = "alloc")]
#[test]
fn test_vec_handles_empty_both_sides() {
    // Empty src - no change
    let mut dst = vec![1, 2, 3];
    let src: Vec<i32> = vec![];
    dst.merge(src);
    assert_eq!(dst, vec![1, 2, 3]);
    
    // Empty dst - gets replaced
    let mut dst: Vec<i32> = vec![];
    let src = vec![1, 2, 3];
    dst.merge(src);
    assert_eq!(dst, vec![1, 2, 3]);
    
    // Both empty
    let mut dst: Vec<i32> = vec![];
    let src: Vec<i32> = vec![];
    dst.merge(src);
    assert_eq!(dst, Vec::<i32>::new());
}

#[cfg(feature = "std")]
#[test]
fn test_map_extend_overwrites_and_preserves() {
    let mut dst = HashMap::new();
    dst.insert("keep".to_string(), "original".to_string());
    dst.insert("overwrite".to_string(), "old".to_string());
    dst.insert("preserve".to_string(), "untouched".to_string());
    
    let mut src = HashMap::new();
    src.insert("overwrite".to_string(), "new".to_string());
    src.insert("add".to_string(), "added".to_string());
    
    dst.merge(src);
    
    // Overwrites existing keys
    assert_eq!(dst.get("overwrite"), Some(&"new".to_string()));
    // Preserves keys not in src
    assert_eq!(dst.get("preserve"), Some(&"untouched".to_string()));
    assert_eq!(dst.get("keep"), Some(&"original".to_string()));
    // Adds new keys
    assert_eq!(dst.get("add"), Some(&"added".to_string()));
    // Total of 4 keys
    assert_eq!(dst.len(), 4);
}

#[cfg(feature = "indexmap")]
#[test]
fn test_indexmap_merge() {
    use indexmap::IndexMap;
    
    let mut dst = IndexMap::new();
    dst.insert("first".to_string(), 1);
    dst.insert("second".to_string(), 2);
    
    let mut src = IndexMap::new();
    src.insert("second".to_string(), 20); // Overwrite
    src.insert("third".to_string(), 3);
    
    dst.merge(src);
    
    assert_eq!(dst.get("first"), Some(&1));
    assert_eq!(dst.get("second"), Some(&20)); // Overwritten
    assert_eq!(dst.get("third"), Some(&3));
}

#[cfg(feature = "std")]
#[test]
fn test_nested_map_values() {
    #[derive(Debug, Clone, PartialEq)]
    struct Config {
        value: i32,
    }
    
    impl DeepMerge for Config {
        fn merge_with_policy(&mut self, other: Self, _policy: &deepmerge::DefaultPolicy) {
            self.value = other.value;
        }
    }
    
    let mut dst: HashMap<String, Config> = HashMap::new();
    dst.insert("a".to_string(), Config { value: 1 });
    dst.insert("b".to_string(), Config { value: 2 });
    
    let mut src: HashMap<String, Config> = HashMap::new();
    src.insert("b".to_string(), Config { value: 20 });
    src.insert("c".to_string(), Config { value: 3 });
    
    dst.merge(src);
    
    assert_eq!(dst.get("a").unwrap().value, 1);
    assert_eq!(dst.get("b").unwrap().value, 20);
    assert_eq!(dst.get("c").unwrap().value, 3);
}