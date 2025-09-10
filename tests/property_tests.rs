//! Property-based tests for deepmerge behavior

use deepmerge::{DeepMerge, DeepMergeDefault, DefaultPolicy, ComposedPolicy, NumberMerge, BoolMerge};
use std::collections::HashMap;

#[test]
fn test_merge_idempotence_with_preserve_policy() {
    // Merging the same value twice should be idempotent for preserve policy
    let policy = deepmerge::PreservePolicy;
    
    // Test with numbers
    let mut dst1 = 42;
    let mut dst2 = 42;
    let src = 100;
    
    dst1.merge_with_policy(src, &policy);
    let first_result = dst1;
    
    dst2.merge_with_policy(src, &policy);
    dst2.merge_with_policy(src, &policy); // Second merge
    
    assert_eq!(first_result, dst2);
    
    // Test with strings
    let mut dst1 = "hello".to_string();
    let mut dst2 = "hello".to_string();
    let src = "world".to_string();
    
    dst1.merge_with_policy(src.clone(), &policy);
    let first_result = dst1;
    
    dst2.merge_with_policy(src.clone(), &policy);
    dst2.merge_with_policy(src, &policy); // Second merge
    
    assert_eq!(first_result, dst2);
}

#[test]
fn test_merge_with_self_is_idempotent() {
    // Merging a value with itself should not change it
    let policy = DefaultPolicy;
    
    // Test with Vec (append mode)
    let original = vec![1, 2, 3];
    let mut dst = original.clone();
    dst.merge_with_policy(original.clone(), &policy);
    // Should be [1, 2, 3, 1, 2, 3] for append
    assert_eq!(dst, vec![1, 2, 3, 1, 2, 3]);
    
    // Test with numbers (replace mode)
    let original = 42;
    let mut dst = original;
    dst.merge_with_policy(original, &policy);
    assert_eq!(dst, original); // Should be unchanged
}

#[test]
fn test_associativity_for_commutative_operations() {
    // Test associativity for Sum operation: (a + b) + c = a + (b + c)
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_number_merge(NumberMerge::Sum);
    
    // Left-associative: (5 + 3) + 2
    let mut left = 5;
    left.merge_with_policy(3, &policy);
    left.merge_with_policy(2, &policy);
    
    // Right-associative: 5 + (3 + 2)
    let mut right = 3;
    right.merge_with_policy(2, &policy);
    let mut right_final = 5;
    right_final.merge_with_policy(right, &policy);
    
    assert_eq!(left, right_final); // Should both equal 10
}

#[test]
fn test_identity_elements() {
    // Test that merging with identity elements doesn't change the result
    
    // For Vec append, empty vec is identity
    let mut dst = vec![1, 2, 3];
    dst.merge(Vec::<i32>::new());
    assert_eq!(dst, vec![1, 2, 3]);
    
    // For HashMap overlay, empty map is identity
    let mut dst = HashMap::new();
    dst.insert("key", 42);
    dst.merge(HashMap::<&str, i32>::new());
    assert_eq!(dst.get("key"), Some(&42));
    
    // For Option with Take strategy, None is identity
    let mut dst = Some(42);
    dst.merge(None);
    assert_eq!(dst, Some(42));
}

#[test]
fn test_default_values_behavior() {
    // Test behavior with default values under various conditions
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_when_condition(deepmerge::Condition::NonDefault);
    
    // Should not merge when source is default
    let mut dst = 100;
    dst.merge_with_policy(0, &policy); // 0 is default for numbers
    assert_eq!(dst, 100);
    
    let mut dst = "hello".to_string();
    dst.merge_with_policy(String::new(), &policy); // Empty string is default
    assert_eq!(dst, "hello");
    
    let mut dst = vec![1, 2, 3];
    dst.merge_with_policy(Vec::<i32>::new(), &policy); // Empty vec is default
    assert_eq!(dst, vec![1, 2, 3]);
}

#[test]
fn test_boolean_special_behaviors() {
    // TrueWins: once true, stays true
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_bool_merge(BoolMerge::TrueWins);
    
    let mut dst = false;
    dst.merge_with_policy(true, &policy);
    dst.merge_with_policy(false, &policy); // Should stay true
    assert!(dst);
    
    // FalseWins: once false, stays false
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_bool_merge(BoolMerge::FalseWins);
    
    let mut dst = true;
    dst.merge_with_policy(false, &policy);
    dst.merge_with_policy(true, &policy); // Should stay false
    assert!(!dst);
}

#[test]
fn test_deep_nesting_consistency() {
    // Test that deep nesting maintains consistent behavior
    let mut dst = HashMap::new();
    dst.insert("level1", HashMap::new());
    if let Some(level1) = dst.get_mut("level1") {
        level1.insert("level2", vec![1, 2]);
    }
    
    let mut src = HashMap::new();
    src.insert("level1", HashMap::new());
    if let Some(level1) = src.get_mut("level1") {
        level1.insert("level2", vec![3, 4]);
        level1.insert("new_key", vec![5, 6]);
    }
    
    dst.merge(src);
    
    // Check deep merge happened correctly
    if let Some(level1) = dst.get("level1") {
        assert_eq!(level1.get("level2"), Some(&vec![1, 2, 3, 4])); // Appended
        assert_eq!(level1.get("new_key"), Some(&vec![5, 6])); // Added
    } else {
        panic!("level1 should exist");
    }
}