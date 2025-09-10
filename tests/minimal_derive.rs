//! Test that demonstrates the derive macro doesn't require Clone or PartialEq
//! These traits are only needed for specific use cases:
//! - Clone: Only needed if you want to use merge_ref methods
//! - PartialEq: Only needed for tests (assert_eq!) or Condition::Changed

use deepmerge::{DeepMerge, DefaultPolicy, Policy};

// Struct WITHOUT Clone or PartialEq
#[derive(DeepMerge)]
struct MinimalConfig {
    name: String,
    count: i32,
    enabled: bool,
}

#[test]
fn test_minimal_derive_no_clone_no_eq() {
    let mut config = MinimalConfig {
        name: "test".to_string(),
        count: 1,
        enabled: false,
    };
    
    let update = MinimalConfig {
        name: "updated".to_string(),
        count: 2,
        enabled: true,
    };
    
    // merge_with_policy works fine without Clone or PartialEq
    config.merge_with_policy(update, &DefaultPolicy);
    
    // We can't use assert_eq! without PartialEq, but we can check fields
    assert!(config.name == "updated");
    assert!(config.count == 2);
    assert!(config.enabled == true);
}

// Struct WITH Clone but WITHOUT PartialEq
#[derive(DeepMerge, Clone)]
struct ClonableConfig {
    name: String,
    value: f64,
}

#[test]
fn test_with_clone_can_use_merge_ref() {
    let mut config = ClonableConfig {
        name: "original".to_string(),
        value: 1.0,
    };
    
    let update = ClonableConfig {
        name: "update".to_string(),
        value: 2.0,
    };
    
    // With Clone, we can use merge_ref
    config.merge_ref(&update, &DefaultPolicy);
    
    // Still can't use assert_eq! but can check fields
    assert!(config.name == "update");
    assert!((config.value - 2.0).abs() < 0.001);
}

// Non-clonable type to prove it works
#[derive(DeepMerge)]
struct NoCopyNoClone {
    data: Vec<u8>,
}

#[derive(DeepMerge)]
struct ContainsNonClonable {
    #[merge(skip)]  // Skip merging this field since Vec<u8> would just replace anyway
    resource: NoCopyNoClone,
    name: String,
}

#[test]
fn test_non_clonable_field() {
    let mut config = ContainsNonClonable {
        resource: NoCopyNoClone { data: vec![1, 2, 3] },
        name: "first".to_string(),
    };
    
    let update = ContainsNonClonable {
        resource: NoCopyNoClone { data: vec![4, 5, 6] },
        name: "second".to_string(),
    };
    
    config.merge_with_policy(update, &DefaultPolicy);
    
    assert!(config.name == "second");
    // resource was skipped, so it keeps original
    assert!(config.resource.data == vec![1, 2, 3]);
}

// Example showing when you DO need these traits
#[derive(DeepMerge, Clone, PartialEq, Debug)]
struct FullFeaturedConfig {
    name: String,
    items: Vec<String>,
}

#[test]
fn test_when_traits_are_needed() {
    let mut config = FullFeaturedConfig {
        name: "test".to_string(),
        items: vec!["a".to_string()],
    };
    
    let update = FullFeaturedConfig {
        name: "new".to_string(),
        items: vec!["b".to_string()],
    };
    
    // Clone enables merge_ref
    let update_ref = &update;
    config.merge_ref(update_ref, &DefaultPolicy);
    
    // PartialEq enables assert_eq! in tests
    assert_eq!(config, FullFeaturedConfig {
        name: "new".to_string(),
        items: vec!["a".to_string(), "b".to_string()],
    });
    
    // PartialEq also enables Condition::Changed (though Vec<T> can't use it without T: PartialEq)
    let policy = deepmerge::ComposedPolicy::new(DefaultPolicy)
        .with_when_condition(deepmerge::Condition::Changed);
    
    // This would use PartialEq if the types supported it
    config.merge_with_policy(update, &policy);
}

// Demonstrate that the derive macro itself generates valid code without requiring traits
#[test]
fn test_derive_generates_valid_impl() {
    // This test just needs to compile to prove the derive macro works
    // without Clone or PartialEq
    
    #[derive(DeepMerge)]
    struct Zero {
        x: i32,
    }
    
    // For generic types, we need to specify what the concrete type will be
    // or add trait bounds if we want to keep it generic
    #[derive(DeepMerge)]
    struct One {
        value: i32,
    }
    
    #[derive(DeepMerge)]
    struct Two {
        first: f64,
        second: bool,
    }
    
    // These compile fine, proving the derive doesn't require Clone/PartialEq
    let mut z = Zero { x: 1 };
    z.merge_with_policy(Zero { x: 2 }, &DefaultPolicy);
    
    let mut o = One { value: 42 };
    o.merge_with_policy(One { value: 99 }, &DefaultPolicy);
    
    let mut t = Two { first: 1.0, second: true };
    t.merge_with_policy(Two { first: 2.0, second: false }, &DefaultPolicy);
}

// Generic types are more complex and need proper trait bounds, 
// but that's orthogonal to the Clone/PartialEq requirement.
// The derive macro itself doesn't require Clone or PartialEq.

// The issue only appears if you try to use merge_ref on a generic type
// without ensuring T: Clone
#[test]
fn test_merge_ref_needs_clone() {
    #[derive(DeepMerge, Clone)]
    struct WithClone {
        x: i32,
    }
    
    let mut w = WithClone { x: 1 };
    let other = WithClone { x: 2 };
    
    // This works because WithClone implements Clone
    w.merge_ref(&other, &DefaultPolicy);
    assert!(w.x == 2);
}