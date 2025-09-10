//! Property-based tests for sequence merge policies
//! 
//! These tests use proptest to verify that sequence merging operations
//! maintain expected invariants across a wide range of inputs.

#![cfg(all(test, feature = "std"))]

use proptest::prelude::*;
use deepmerge::prelude::*;
use std::collections::HashSet;

// ============================================================================
// Basic Append/Prepend Properties
// ============================================================================

proptest! {
    #[test]
    fn prop_append_preserves_length(
        mut vec1 in prop::collection::vec(0i32..100, 0..50),
        vec2 in prop::collection::vec(0i32..100, 0..50)
    ) {
        let len1 = vec1.len();
        let len2 = vec2.len();
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(SequenceMerge::Append);
        
        vec1.merge_with_policy(vec2, &policy);
        
        prop_assert_eq!(vec1.len(), len1 + len2);
    }
    
    #[test]
    fn prop_prepend_preserves_length(
        mut vec1 in prop::collection::vec(0i32..100, 0..50),
        vec2 in prop::collection::vec(0i32..100, 0..50)
    ) {
        let len1 = vec1.len();
        let len2 = vec2.len();
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(SequenceMerge::Prepend);
        
        vec1.merge_with_policy(vec2, &policy);
        
        prop_assert_eq!(vec1.len(), len1 + len2);
    }
    
    #[test]
    fn prop_append_preserves_order(
        vec1 in prop::collection::vec(0i32..100, 0..20),
        vec2 in prop::collection::vec(100i32..200, 0..20)
    ) {
        let mut result = vec1.clone();
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(SequenceMerge::Append);
        
        result.merge_with_policy(vec2.clone(), &policy);
        
        // Check that vec1 elements come first
        for (i, &val) in vec1.iter().enumerate() {
            prop_assert_eq!(result[i], val);
        }
        
        // Check that vec2 elements come after
        for (i, &val) in vec2.iter().enumerate() {
            prop_assert_eq!(result[vec1.len() + i], val);
        }
    }
    
    #[test]
    fn prop_prepend_preserves_order(
        vec1 in prop::collection::vec(0i32..100, 0..20),
        vec2 in prop::collection::vec(100i32..200, 0..20)
    ) {
        let mut result = vec1.clone();
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(SequenceMerge::Prepend);
        
        result.merge_with_policy(vec2.clone(), &policy);
        
        // Check that vec2 elements come first
        for (i, &val) in vec2.iter().enumerate() {
            prop_assert_eq!(result[i], val);
        }
        
        // Check that vec1 elements come after
        for (i, &val) in vec1.iter().enumerate() {
            prop_assert_eq!(result[vec2.len() + i], val);
        }
    }
}

// ============================================================================
// Union/Intersect Properties with Deduplication
// ============================================================================

proptest! {
    #[test]
    fn prop_union_contains_all_unique_elements(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result = vec1.clone();
        
        // Use explicit union helper that deduplicates
        deepmerge::vec_union_dedup(&mut result, vec2.clone());
        
        // Collect all unique elements from both inputs
        let mut expected: HashSet<i32> = HashSet::new();
        expected.extend(&vec1);
        expected.extend(&vec2);
        
        // Result should contain all unique elements
        let result_set: HashSet<i32> = result.iter().cloned().collect();
        prop_assert_eq!(result_set, expected);
    }
    
    #[test]
    fn prop_union_no_duplicates(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result = vec1.clone();
        
        deepmerge::vec_union_dedup(&mut result, vec2);
        
        // Check no duplicates in result
        let mut seen = HashSet::new();
        for val in &result {
            prop_assert!(seen.insert(val), "Found duplicate: {}", val);
        }
    }
    
    #[test]
    fn prop_intersect_contains_only_common_elements(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result = vec1.clone();
        
        deepmerge::vec_intersect_dedup(&mut result, vec2.clone());
        
        // Calculate expected intersection
        let set1: HashSet<i32> = vec1.iter().cloned().collect();
        let set2: HashSet<i32> = vec2.iter().cloned().collect();
        let expected: HashSet<i32> = set1.intersection(&set2).cloned().collect();
        
        // Result should only contain common elements
        let result_set: HashSet<i32> = result.iter().cloned().collect();
        prop_assert_eq!(result_set, expected);
    }
    
    #[test]
    fn prop_intersect_no_duplicates(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result = vec1.clone();
        
        deepmerge::vec_intersect_dedup(&mut result, vec2);
        
        // Check no duplicates in result
        let mut seen = HashSet::new();
        for val in &result {
            prop_assert!(seen.insert(val), "Found duplicate: {}", val);
        }
    }
}

// ============================================================================
// Deduplication Properties
// ============================================================================

proptest! {
    #[test]
    fn prop_append_with_dedupe_no_duplicates(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result = vec1.clone();
        
        deepmerge::vec_append_with_dedupe(&mut result, vec2);
        
        // Check no duplicates
        let mut seen = HashSet::new();
        for val in &result {
            prop_assert!(seen.insert(val), "Found duplicate: {}", val);
        }
    }
    
    #[test]
    fn prop_prepend_with_dedupe_no_duplicates(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result = vec1.clone();
        
        deepmerge::vec_prepend_with_dedupe(&mut result, vec2);
        
        // Check no duplicates
        let mut seen = HashSet::new();
        for val in &result {
            prop_assert!(seen.insert(val), "Found duplicate: {}", val);
        }
    }
    
    #[test]
    fn prop_dedupe_preserves_first_occurrence_order(
        vec in prop::collection::vec(0i32..20, 0..50)
    ) {
        let mut deduped = Vec::new();
        let mut seen = HashSet::new();
        
        // Manual deduplication preserving first occurrence
        for val in &vec {
            if seen.insert(val) {
                deduped.push(*val);
            }
        }
        
        // Apply dedupe via merge
        let mut result = vec.clone();
        let empty = Vec::new();
        deepmerge::vec_append_with_dedupe(&mut result, empty);
        
        prop_assert_eq!(result, deduped);
    }
}

// ============================================================================
// Edge Cases and Invariants
// ============================================================================

proptest! {
    #[test]
    fn prop_empty_vec_merge_identity(
        vec in prop::collection::vec(0i32..100, 0..50),
        merge_type in prop::sample::select(vec![
            SequenceMerge::Append,
            SequenceMerge::Prepend,
            SequenceMerge::Union,
        ])
    ) {
        let mut result = vec.clone();
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(merge_type);
        
        result.merge_with_policy(Vec::new(), &policy);
        
        // Merging with empty should not change the vector
        prop_assert_eq!(result, vec);
    }
    
    #[test]
    fn prop_intersect_with_empty_is_empty(
        vec in prop::collection::vec(0i32..100, 1..50)
    ) {
        let mut result = vec;
        
        deepmerge::vec_intersect_dedup(&mut result, Vec::new());
        
        prop_assert!(result.is_empty());
    }
    
    #[test]
    fn prop_union_commutative_as_sets(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result1 = vec1.clone();
        let mut result2 = vec2.clone();
        
        deepmerge::vec_union_dedup(&mut result1, vec2.clone());
        deepmerge::vec_union_dedup(&mut result2, vec1);
        
        // As sets, they should be equal
        let set1: HashSet<i32> = result1.iter().cloned().collect();
        let set2: HashSet<i32> = result2.iter().cloned().collect();
        
        prop_assert_eq!(set1, set2);
    }
    
    #[test]
    fn prop_intersect_commutative(
        vec1 in prop::collection::vec(0i32..50, 0..30),
        vec2 in prop::collection::vec(0i32..50, 0..30)
    ) {
        let mut result1 = vec1.clone();
        let mut result2 = vec2.clone();
        
        deepmerge::vec_intersect_dedup(&mut result1, vec2.clone());
        deepmerge::vec_intersect_dedup(&mut result2, vec1);
        
        // As sets, they should be equal
        let set1: HashSet<i32> = result1.iter().cloned().collect();
        let set2: HashSet<i32> = result2.iter().cloned().collect();
        
        prop_assert_eq!(set1, set2);
    }
}

// ============================================================================
// Properties for Ord-only types (without Hash)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct OrdOnly {
    value: i32,
}

proptest! {
    #[test]
    fn prop_union_ord_contains_all_unique(
        values1 in prop::collection::vec(0i32..50, 0..20),
        values2 in prop::collection::vec(0i32..50, 0..20)
    ) {
        let vec1: Vec<OrdOnly> = values1.iter().map(|&v| OrdOnly { value: v }).collect();
        let vec2: Vec<OrdOnly> = values2.iter().map(|&v| OrdOnly { value: v }).collect();
        
        let mut result = vec1.clone();
        deepmerge::vec_union_dedup_ord(&mut result, vec2.clone());
        
        // Check all unique values are present
        let mut all_values = vec1;
        all_values.extend(vec2);
        all_values.sort();
        all_values.dedup();
        
        let mut sorted_result = result.clone();
        sorted_result.sort();
        
        prop_assert_eq!(sorted_result, all_values);
    }
    
    #[test]
    fn prop_intersect_ord_contains_only_common(
        values1 in prop::collection::vec(0i32..50, 0..20),
        values2 in prop::collection::vec(0i32..50, 0..20)
    ) {
        let vec1: Vec<OrdOnly> = values1.iter().map(|&v| OrdOnly { value: v }).collect();
        let vec2: Vec<OrdOnly> = values2.iter().map(|&v| OrdOnly { value: v }).collect();
        
        let mut result = vec1.clone();
        deepmerge::vec_intersect_dedup_ord(&mut result, vec2.clone());
        
        // Every element in result should be in both original vectors
        for item in &result {
            prop_assert!(vec1.contains(item));
            prop_assert!(vec2.contains(item));
        }
        
        // No duplicates
        let mut sorted = result.clone();
        sorted.sort();
        sorted.dedup();
        prop_assert_eq!(sorted.len(), result.len());
    }
}

// ============================================================================
// String Vector Properties (Common Use Case)
// ============================================================================

proptest! {
    #[test]
    fn prop_string_vec_union_no_duplicates(
        vec1 in prop::collection::vec("[a-z]{1,5}", 0..20),
        vec2 in prop::collection::vec("[a-z]{1,5}", 0..20)
    ) {
        let mut result = vec1.clone();
        
        deepmerge::vec_union_dedup(&mut result, vec2);
        
        // Check no duplicates
        let mut seen = HashSet::new();
        for val in &result {
            prop_assert!(seen.insert(val.clone()), "Found duplicate: {}", val);
        }
    }
    
    #[test]
    fn prop_string_vec_append_dedupe_preserves_all_unique(
        vec1 in prop::collection::vec("[a-z]{1,5}", 0..20),
        vec2 in prop::collection::vec("[a-z]{1,5}", 0..20)
    ) {
        let mut all_unique = HashSet::new();
        all_unique.extend(vec1.clone());
        all_unique.extend(vec2.clone());
        
        let mut result = vec1;
        deepmerge::vec_append_with_dedupe(&mut result, vec2);
        
        let result_set: HashSet<String> = result.iter().cloned().collect();
        prop_assert_eq!(result_set, all_unique);
    }
}

// ============================================================================
// Condition-based Merge Properties
// ============================================================================

proptest! {
    #[test]
    fn prop_non_empty_condition_skips_empty(
        mut vec1 in prop::collection::vec(0i32..100, 1..20)
    ) {
        let original = vec1.clone();
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(SequenceMerge::Append)
            .with_when_condition(Condition::NonEmpty);
        
        vec1.merge_with_policy(Vec::new(), &policy);
        
        // Should not change when merging with empty
        prop_assert_eq!(vec1, original);
    }
    
    #[test]
    fn prop_non_empty_condition_applies_non_empty(
        mut vec1 in prop::collection::vec(0i32..100, 0..20),
        vec2 in prop::collection::vec(0i32..100, 1..20) // non-empty
    ) {
        let original_len = vec1.len();
        let vec2_len = vec2.len();
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(SequenceMerge::Append)
            .with_when_condition(Condition::NonEmpty);
        
        vec1.merge_with_policy(vec2, &policy);
        
        // Should merge when source is non-empty
        prop_assert_eq!(vec1.len(), original_len + vec2_len);
    }
}

// ============================================================================
// Stress Tests with Large Inputs
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10))]
    
    #[test]
    fn prop_large_vec_union_performance(
        vec1 in prop::collection::vec(0i32..1000, 100..500),
        vec2 in prop::collection::vec(0i32..1000, 100..500)
    ) {
        let mut result = vec1.clone();
        
        deepmerge::vec_union_dedup(&mut result, vec2.clone());
        
        // Should complete without panic and have no duplicates
        let mut seen = HashSet::new();
        for val in &result {
            prop_assert!(seen.insert(*val));
        }
        
        // All unique values should be present
        let mut expected: HashSet<i32> = HashSet::new();
        expected.extend(&vec1);
        expected.extend(&vec2);
        
        let result_set: HashSet<i32> = result.iter().cloned().collect();
        prop_assert_eq!(result_set.len(), expected.len());
    }
}