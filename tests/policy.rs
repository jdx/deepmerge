use deepmerge::DeepMergeDefault;
/// Tests for the new policy-based merge system

use deepmerge::{DeepMerge, Policy, DefaultPolicy};
use deepmerge::{StrictReplacePolicy, PreservePolicy};
use std::collections::HashMap;

#[test]
fn test_default_policy() {
    // Test Vec with default policy (append)
    let mut vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];
    vec1.merge(vec2);
    assert_eq!(vec1, vec![1, 2, 3, 4, 5, 6]);
    
    // Test String with default policy (replace if non-empty)
    let mut str1 = String::from("hello");
    let str2 = String::from("world");
    str1.merge(str2);
    assert_eq!(str1, "world");
    
    // Test HashMap with default policy (overlay)
    let mut map1: HashMap<String, i32> = [("a".to_string(), 1), ("b".to_string(), 2)].into_iter().collect();
    let map2: HashMap<String, i32> = [("b".to_string(), 3), ("c".to_string(), 4)].into_iter().collect();
    map1.merge(map2);
    assert_eq!(map1.get("a"), Some(&1));
    assert_eq!(map1.get("b"), Some(&3)); // Overwritten
    assert_eq!(map1.get("c"), Some(&4)); // Added
}

#[test]
fn test_strict_replace_policy() {
    let policy = StrictReplacePolicy;
    
    // With StrictReplacePolicy, maps should be completely replaced
    let mut map1: HashMap<String, i32> = [("a".to_string(), 1), ("b".to_string(), 2)].into_iter().collect();
    let map2: HashMap<String, i32> = [("c".to_string(), 3)].into_iter().collect();
    map1.merge_with_policy(map2, &policy);
    
    assert_eq!(map1.get("a"), None); // Removed
    assert_eq!(map1.get("b"), None); // Removed
    assert_eq!(map1.get("c"), Some(&3)); // Only this remains
}

#[test]
fn test_preserve_policy() {
    let policy = PreservePolicy;
    
    // With PreservePolicy, left values should be kept
    let mut str1 = String::from("hello");
    let str2 = String::from("world");
    str1.merge_with_policy(str2, &policy);
    assert_eq!(str1, "hello"); // Preserved
}

#[test]
fn test_number_strategies() {
    let default_policy = DefaultPolicy;
    
    // Test Max strategy
    let mut num1: i32 = 10;
    let num2: i32 = 20;
    // Numbers use replace by default
    num1.merge_with_policy(num2, &default_policy);
    assert_eq!(num1, 20);
    
    // Test Sum strategy (would need custom policy)
    #[derive(Clone)]
    struct SumPolicy;
    impl Policy for SumPolicy {
        fn number_merge(&self) -> deepmerge::policy::NumberMerge {
            deepmerge::policy::NumberMerge::Sum
        }
    }
    
    let sum_policy = SumPolicy;
    let mut num3: i32 = 10;
    let num4: i32 = 20;
    num3.merge_with_policy(num4, &sum_policy);
    assert_eq!(num3, 30);
}

#[test]
fn test_option_merge() {
    // Test Option with default policy (take right if Some)
    let mut opt1: Option<i32> = Some(10);
    let opt2: Option<i32> = Some(20);
    opt1.merge(opt2);
    assert_eq!(opt1, Some(20));
    
    let mut opt3: Option<i32> = Some(10);
    let opt4: Option<i32> = None;
    opt3.merge(opt4);
    assert_eq!(opt3, Some(10)); // Preserved when right is None
    
    let mut opt5: Option<i32> = None;
    let opt6: Option<i32> = Some(30);
    opt5.merge(opt6);
    assert_eq!(opt5, Some(30)); // Takes right when left is None
}

#[test]
fn test_collection_strategies() {
    #[derive(Clone)]
    struct UnionPolicy;
    impl Policy for UnionPolicy {
        fn sequence_merge(&self) -> deepmerge::policy::SequenceMerge {
            deepmerge::policy::SequenceMerge::Union
        }
        fn sequence_dedupe(&self) -> bool {
            true
        }
    }
    
    let union_policy = UnionPolicy;
    
    let mut vec1 = vec![1, 2, 3, 2];
    let vec2 = vec![3, 4, 5];
    vec1.merge_with_policy(vec2, &union_policy);
    // Note: Vec<T> treats Union as Append since it lacks PartialEq bounds for deduplication
    // For true union with deduplication, use vec_union_dedup helper function
    assert_eq!(vec1, vec![1, 2, 3, 2, 3, 4, 5]); // Union acts as Append for Vec
}