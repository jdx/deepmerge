use deepmerge::{deep_merge, DeepMerge, ComposedPolicy, DefaultPolicy};
use deepmerge::policy::SequenceMerge;
#[cfg(feature = "std")]
use deepmerge::{vec_union_dedup, vec_intersect_dedup};
#[cfg(not(feature = "std"))]
use deepmerge::{vec_union_dedup_ord, vec_intersect_dedup_ord};

#[test]
#[cfg(feature = "std")]
fn test_vec_union_with_hashable_types() {
    // Test with integers using the helper function
    let mut vec1 = vec![1, 2, 3, 2, 4];
    let vec2 = vec![3, 4, 5, 6, 3];
    vec_union_dedup(&mut vec1, vec2);
    assert_eq!(vec1, vec![1, 2, 3, 4, 5, 6]);
    
    // Test with strings
    let mut vec1 = vec!["a".to_string(), "b".to_string(), "c".to_string(), "b".to_string()];
    let vec2 = vec!["c".to_string(), "d".to_string(), "e".to_string()];
    vec_union_dedup(&mut vec1, vec2);
    assert_eq!(vec1, vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string(), "e".to_string()]);
}

#[test]
#[cfg(feature = "std")]
fn test_vec_intersect_with_hashable_types() {
    // Test with integers - intersect deduplicates
    let mut vec1 = vec![1, 2, 3, 4, 2, 3];
    let vec2 = vec![2, 3, 5, 3];
    vec_intersect_dedup(&mut vec1, vec2);
    assert_eq!(vec1, vec![2, 3]); // Deduplicates during intersection
    
    // Test with no common elements
    let mut vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];
    vec_intersect_dedup(&mut vec1, vec2);
    assert_eq!(vec1, Vec::<i32>::new());
    
    // Test with all common elements
    let mut vec1 = vec![1, 2, 3];
    let vec2 = vec![3, 2, 1, 4];
    vec_intersect_dedup(&mut vec1, vec2);
    assert_eq!(vec1, vec![1, 2, 3]);
}

#[test]
#[cfg(feature = "std")]
fn test_vec_union_preserves_order() {
    // Order from first vec should be preserved
    let mut vec1 = vec![3, 1, 2];
    let vec2 = vec![4, 2, 5, 1];
    vec_union_dedup(&mut vec1, vec2);
    assert_eq!(vec1, vec![3, 1, 2, 4, 5]);
}

// Test with types that are only Ord (not Hash)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct OrdOnly {
    value: i32,
}

#[test]
#[cfg(feature = "alloc")]
fn test_vec_union_with_ord_only_types() {
    use deepmerge::vec_union_dedup_ord;
    
    let mut vec1 = vec![
        OrdOnly { value: 1 },
        OrdOnly { value: 2 },
        OrdOnly { value: 3 },
        OrdOnly { value: 2 },
    ];
    let vec2 = vec![
        OrdOnly { value: 3 },
        OrdOnly { value: 4 },
        OrdOnly { value: 5 },
    ];
    vec_union_dedup_ord(&mut vec1, vec2);
    assert_eq!(vec1, vec![
        OrdOnly { value: 1 },
        OrdOnly { value: 2 },
        OrdOnly { value: 3 },
        OrdOnly { value: 4 },
        OrdOnly { value: 5 },
    ]);
}

#[test]
#[cfg(feature = "alloc")]
fn test_vec_intersect_with_ord_only_types() {
    use deepmerge::vec_intersect_dedup_ord;
    
    let mut vec1 = vec![
        OrdOnly { value: 1 },
        OrdOnly { value: 2 },
        OrdOnly { value: 3 },
        OrdOnly { value: 2 },
    ];
    let vec2 = vec![
        OrdOnly { value: 2 },
        OrdOnly { value: 3 },
        OrdOnly { value: 5 },
    ];
    vec_intersect_dedup_ord(&mut vec1, vec2);
    assert_eq!(vec1, vec![
        OrdOnly { value: 2 },
        OrdOnly { value: 3 },
    ]); // Deduplicates during intersection
}

// Test with types that have no ordering or hashing
#[derive(Debug, Clone)]
struct NoTraits {
    value: i32,
}

#[test]
fn test_vec_union_falls_back_to_append_without_traits() {
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Union);
    
    let mut vec1 = vec![
        NoTraits { value: 1 },
        NoTraits { value: 2 },
    ];
    let vec2 = vec![
        NoTraits { value: 2 },
        NoTraits { value: 3 },
    ];
    vec1.merge_with_policy(vec2, &policy);
    // Without Eq/Hash/Ord, Union falls back to Append
    assert_eq!(vec1.len(), 4);
    assert_eq!(vec1[0].value, 1);
    assert_eq!(vec1[1].value, 2);
    assert_eq!(vec1[2].value, 2);
    assert_eq!(vec1[3].value, 3);
}

#[test]
fn test_vec_append_and_prepend_still_work() {
    // Ensure Append still works
    let mut vec1 = vec![1, 2, 3];
    let vec2 = vec![3, 4, 5];
    deep_merge(&mut vec1, vec2); // Default is Append
    assert_eq!(vec1, vec![1, 2, 3, 3, 4, 5]);
    
    // Ensure Prepend still works
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Prepend);
    
    let mut vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];
    vec1.merge_with_policy(vec2, &policy);
    assert_eq!(vec1, vec![4, 5, 6, 1, 2, 3]);
}

#[test]
#[cfg(feature = "std")]
fn test_vec_empty_cases() {
    // Union with empty
    let mut vec1 = vec![1, 2, 3];
    let vec2: Vec<i32> = vec![];
    vec_union_dedup(&mut vec1, vec2);
    assert_eq!(vec1, vec![1, 2, 3]);
    
    let mut vec1: Vec<i32> = vec![];
    let vec2 = vec![1, 2, 3];
    vec_union_dedup(&mut vec1, vec2);
    assert_eq!(vec1, vec![1, 2, 3]);
    
    // Intersect with empty
    let mut vec1 = vec![1, 2, 3];
    let vec2: Vec<i32> = vec![];
    vec_intersect_dedup(&mut vec1, vec2);
    assert_eq!(vec1, Vec::<i32>::new());
    
    let mut vec1: Vec<i32> = vec![];
    let vec2 = vec![1, 2, 3];
    vec_intersect_dedup(&mut vec1, vec2);
    assert_eq!(vec1, Vec::<i32>::new());
}