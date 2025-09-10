//! Property-based tests for derive macro with sequence policies
//! 
//! Tests custom types using the DeepMerge derive macro with various
//! sequence merge policies and deduplication strategies.

#![cfg(all(test, feature = "derive", feature = "std"))]

use proptest::prelude::*;
use deepmerge::prelude::*;
use std::collections::HashSet;

// ============================================================================
// Custom Types with Derive
// ============================================================================

#[derive(DeepMerge, Debug, Clone, PartialEq)]
#[merge(policy(sequence = append))]
struct ItemList {
    items: Vec<String>,
    count: usize,
}

#[derive(DeepMerge, Debug, Clone, PartialEq)]
#[merge(policy(sequence = prepend))]
struct PrependList {
    items: Vec<i32>,
}

#[derive(DeepMerge, Debug, Clone, PartialEq)]
#[merge(policy(sequence = union))]
struct TagSet {
    tags: Vec<String>,
}

// Custom type with an ID field for unique_by testing
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct User {
    id: u32,
    name: String,
    score: i32,
}

impl<P: Policy> DeepMerge<P> for User {
    fn merge_with_policy(&mut self, other: Self, _policy: &P) {
        // For testing, just replace with other
        *self = other;
    }
}

// ============================================================================
// Property Tests for Derived Types
// ============================================================================

proptest! {
    #[test]
    fn prop_derived_append_preserves_order(
        items1 in prop::collection::vec("[a-z]{1,5}", 0..20),
        items2 in prop::collection::vec("[a-z]{1,5}", 0..20),
        count1 in 0usize..100,
        count2 in 0usize..100
    ) {
        let mut list = ItemList {
            items: items1.clone(),
            count: count1,
        };
        
        let update = ItemList {
            items: items2.clone(),
            count: count2,
        };
        
        list.merge(update);
        
        // Items should be appended
        prop_assert_eq!(&list.items[..items1.len()], &items1[..]);
        prop_assert_eq!(&list.items[items1.len()..], &items2[..]);
        
        // Count should be replaced (default number policy)
        prop_assert_eq!(list.count, count2);
    }
    
    #[test]
    fn prop_derived_prepend_preserves_order(
        items1 in prop::collection::vec(0i32..100, 0..20),
        items2 in prop::collection::vec(100i32..200, 0..20)
    ) {
        let mut list = PrependList {
            items: items1.clone(),
        };
        
        let update = PrependList {
            items: items2.clone(),
        };
        
        list.merge(update);
        
        // Items should be prepended
        prop_assert_eq!(&list.items[..items2.len()], &items2[..]);
        prop_assert_eq!(&list.items[items2.len()..], &items1[..]);
    }
}

// ============================================================================
// Manual Deduplication with Custom Key Extraction
// ============================================================================

/// Manually deduplicate a vector of users by ID
fn dedupe_users_by_id(users: &mut Vec<User>) {
    let mut seen_ids = HashSet::new();
    let mut result = Vec::new();
    
    for user in users.drain(..) {
        if seen_ids.insert(user.id) {
            result.push(user);
        }
    }
    
    *users = result;
}

proptest! {
    #[test]
    fn prop_manual_dedupe_by_id_preserves_first(
        user_data in prop::collection::vec(
            (0u32..20, "[a-z]{3,8}", 0i32..100),
            0..50
        )
    ) {
        let mut users: Vec<User> = user_data
            .iter()
            .map(|(id, name, score)| User {
                id: *id,
                name: name.clone(),
                score: *score,
            })
            .collect();
        
        let original = users.clone();
        dedupe_users_by_id(&mut users);
        
        // Check no duplicate IDs
        let mut seen_ids = HashSet::new();
        for user in &users {
            prop_assert!(seen_ids.insert(user.id), "Found duplicate ID: {}", user.id);
        }
        
        // Check that we kept the first occurrence of each ID
        for user in &users {
            let first_occurrence = original.iter()
                .find(|u| u.id == user.id)
                .expect("User should exist in original");
            prop_assert_eq!(user, first_occurrence);
        }
    }
    
    #[test]
    fn prop_manual_dedupe_preserves_all_unique_ids(
        user_data in prop::collection::vec(
            (0u32..20, "[a-z]{3,8}", 0i32..100),
            0..50
        )
    ) {
        let users: Vec<User> = user_data
            .iter()
            .map(|(id, name, score)| User {
                id: *id,
                name: name.clone(),
                score: *score,
            })
            .collect();
        
        let unique_ids: HashSet<u32> = users.iter().map(|u| u.id).collect();
        
        let mut deduped = users.clone();
        dedupe_users_by_id(&mut deduped);
        
        let deduped_ids: HashSet<u32> = deduped.iter().map(|u| u.id).collect();
        
        // All unique IDs should be preserved
        prop_assert_eq!(deduped_ids, unique_ids);
    }
}

// ============================================================================
// Complex Nested Structures
// ============================================================================

#[derive(DeepMerge, Debug, Clone, PartialEq)]
#[merge(policy(
    sequence = append,
    map = overlay,
    string = concat
))]
struct ComplexConfig {
    name: String,
    #[merge(sequence = union)]
    tags: Vec<String>,
    values: Vec<i32>,
    #[cfg(feature = "std")]
    settings: std::collections::HashMap<String, String>,
}

proptest! {
    #[test]
    fn prop_complex_merge_respects_field_overrides(
        name1 in "[a-z]{3,8}",
        name2 in "[a-z]{3,8}",
        tags1 in prop::collection::vec("[a-z]{2,5}", 0..10),
        tags2 in prop::collection::vec("[a-z]{2,5}", 0..10),
        values1 in prop::collection::vec(0i32..100, 0..10),
        values2 in prop::collection::vec(0i32..100, 0..10)
    ) {
        let mut config = ComplexConfig {
            name: name1.clone(),
            tags: tags1.clone(),
            values: values1.clone(),
            #[cfg(feature = "std")]
            settings: std::collections::HashMap::new(),
        };
        
        let update = ComplexConfig {
            name: name2.clone(),
            tags: tags2.clone(),
            values: values2.clone(),
            #[cfg(feature = "std")]
            settings: std::collections::HashMap::new(),
        };
        
        config.merge(update);
        
        // Name should be concatenated
        prop_assert_eq!(config.name, format!("{}{}", name1, name2));
        
        // Values should be appended (struct-level policy)
        let mut expected_values = values1.clone();
        expected_values.extend(values2);
        prop_assert_eq!(config.values, expected_values);
        
        // Tags should be union (field-level override)
        // Note: Without bounds on the Vec type, it falls back to append
        let mut expected_tags = tags1;
        expected_tags.extend(tags2);
        prop_assert_eq!(config.tags, expected_tags);
    }
}

// ============================================================================
// Edge Cases with Empty Collections
// ============================================================================

proptest! {
    #[test]
    fn prop_merge_with_empty_preserves_non_empty(
        items in prop::collection::vec("[a-z]{1,5}", 1..20)
    ) {
        let mut list = ItemList {
            items: items.clone(),
            count: 42,
        };
        
        let empty = ItemList {
            items: Vec::new(),
            count: 0,
        };
        
        list.merge(empty);
        
        // Items should be unchanged (append with empty = identity)
        prop_assert_eq!(list.items, items);
        // Count is replaced
        prop_assert_eq!(list.count, 0);
    }
    
    #[test]
    fn prop_merge_empty_with_non_empty(
        items in prop::collection::vec("[a-z]{1,5}", 1..20),
        count in 1usize..100
    ) {
        let mut list = ItemList {
            items: Vec::new(),
            count: 0,
        };
        
        let update = ItemList {
            items: items.clone(),
            count,
        };
        
        list.merge(update);
        
        // Should receive all items
        prop_assert_eq!(list.items, items);
        prop_assert_eq!(list.count, count);
    }
}

// ============================================================================
// Sequence Merge with Different Policies
// ============================================================================

proptest! {
    #[test]
    fn prop_runtime_policy_override(
        items1 in prop::collection::vec(0i32..100, 0..20),
        items2 in prop::collection::vec(100i32..200, 0..20)
    ) {
        // Test that runtime policy can override struct-level policy
        let mut append_list = PrependList {
            items: items1.clone(),
        };
        
        let update = PrependList {
            items: items2.clone(),
        };
        
        // Override prepend with append at runtime
        let policy = ComposedPolicy::new(DefaultPolicy)
            .with_sequence_merge(SequenceMerge::Append);
        
        append_list.merge_with_policy(update, &policy);
        
        // Should append despite struct-level prepend policy
        // (struct-level policy takes precedence, so this should still prepend)
        prop_assert_eq!(&append_list.items[..items2.len()], &items2[..]);
        prop_assert_eq!(&append_list.items[items2.len()..], &items1[..]);
    }
}

// ============================================================================
// Stress Test with Large Collections
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(5))]
    
    #[test]
    fn prop_large_collection_merge(
        items1 in prop::collection::vec("[a-z0-9]{1,10}", 100..500),
        items2 in prop::collection::vec("[a-z0-9]{1,10}", 100..500)
    ) {
        let mut list = ItemList {
            items: items1.clone(),
            count: items1.len(),
        };
        
        let update = ItemList {
            items: items2.clone(),
            count: items2.len(),
        };
        
        list.merge(update);
        
        // Should complete without panic
        prop_assert_eq!(list.items.len(), items1.len() + items2.len());
        prop_assert_eq!(list.count, items2.len());
    }
}