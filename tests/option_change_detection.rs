use deepmerge::{DeepMerge, ComposedPolicy, DefaultPolicy};
use deepmerge::DeepMergeDefault;
use deepmerge::{option_merge_if_changed, option_merge_with_key};
use deepmerge::policy::{Condition, OptionMerge};

#[test]
fn test_option_conditions_without_partialeq() {
    // Without PartialEq, Condition::Changed can't detect actual changes
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_when_condition(Condition::Changed);
    
    #[derive(Debug, Clone)]
    struct NoEq {
        value: i32,
    }
    
    impl DeepMerge<ComposedPolicy<DefaultPolicy>> for NoEq {
        fn merge_with_policy(&mut self, other: Self, _policy: &ComposedPolicy<DefaultPolicy>) {
            self.value = other.value;
        }
    }
    
    let mut dst = Some(NoEq { value: 42 });
    let src = Some(NoEq { value: 42 }); // Same value but can't detect
    dst.merge_with_policy(src, &policy);
    // Will merge anyway because we can't check equality
    assert_eq!(dst.unwrap().value, 42);
}

#[test]
fn test_option_merge_if_changed() {
    // For basic types like i32, we need to wrap them in a struct that implements DeepMerge
    #[derive(Clone, PartialEq, Debug)]
    struct Value {
        val: i32,
    }
    
    impl<P: deepmerge::Policy> DeepMerge<P> for Value {
        fn merge_with_policy(&mut self, other: Self, _policy: &P) {
            self.val = other.val;
        }
    }
    
    // Test with values that are equal - should not merge
    let mut dst = Some(Value { val: 42 });
    let src = Some(Value { val: 42 });
    option_merge_if_changed(&mut dst, src, &DefaultPolicy);
    assert_eq!(dst, Some(Value { val: 42 }));
    
    // Test with different values - should merge
    let mut dst = Some(Value { val: 42 });
    let src = Some(Value { val: 100 });
    option_merge_if_changed(&mut dst, src, &DefaultPolicy);
    assert_eq!(dst, Some(Value { val: 100 }));
    
    // Test None to Some - should merge
    let mut dst: Option<Value> = None;
    let src = Some(Value { val: 42 });
    option_merge_if_changed(&mut dst, src, &DefaultPolicy);
    assert_eq!(dst, Some(Value { val: 42 }));
    
    // Test Some to None - should merge
    let mut dst = Some(Value { val: 42 });
    let src: Option<Value> = None;
    option_merge_if_changed(&mut dst, src, &DefaultPolicy);
    assert_eq!(dst, None);
    
    // Test both None - should not merge (they're equal)
    let mut dst: Option<Value> = None;
    let src: Option<Value> = None;
    option_merge_if_changed(&mut dst, src, &DefaultPolicy);
    assert_eq!(dst, None);
}

#[test]
fn test_option_merge_if_changed_with_preserve() {
    #[derive(Clone, PartialEq, Debug)]
    struct Value {
        val: i32,
    }
    
    impl<P: deepmerge::Policy> DeepMerge<P> for Value {
        fn merge_with_policy(&mut self, other: Self, _policy: &P) {
            self.val = other.val;
        }
    }
    
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_option_merge(OptionMerge::Preserve);
    
    // Even if values differ, Preserve keeps the original
    let mut dst = Some(Value { val: 42 });
    let src = Some(Value { val: 100 });
    option_merge_if_changed(&mut dst, src, &policy);
    assert_eq!(dst, Some(Value { val: 42 }));
}

#[test]
fn test_option_merge_with_key() {
    #[derive(DeepMerge, Clone, PartialEq, Debug)]
    struct User {
        id: u32,
        name: String,
        score: i32,
    }
    
    // Key extractor function
    fn get_id(user: &User) -> u32 {
        user.id
    }
    
    // Test same ID - should not merge
    let mut dst = Some(User { 
        id: 1, 
        name: "Alice".to_string(),
        score: 100
    });
    let src = Some(User { 
        id: 1, 
        name: "Alice Updated".to_string(),
        score: 110
    });
    option_merge_with_key(&mut dst, src, &DefaultPolicy, get_id);
    assert_eq!(dst.as_ref().unwrap().name, "Alice"); // Unchanged
    assert_eq!(dst.as_ref().unwrap().score, 100);
    
    // Test different ID - should merge
    let src = Some(User { 
        id: 2, 
        name: "Bob".to_string(),
        score: 90
    });
    option_merge_with_key(&mut dst, src, &DefaultPolicy, get_id);
    assert_eq!(dst.as_ref().unwrap().id, 2);
    assert_eq!(dst.as_ref().unwrap().name, "Bob");
    assert_eq!(dst.as_ref().unwrap().score, 90);
}

#[test]
fn test_option_merge_with_key_complex() {
    #[derive(DeepMerge, Clone, PartialEq, Debug)]
    struct Config {
        version: String,
        features: Vec<String>,
    }
    
    // Key based on version
    fn get_version(config: &Config) -> String {
        config.version.clone()
    }
    
    let mut dst = Some(Config {
        version: "1.0".to_string(),
        features: vec!["feature1".to_string()],
    });
    
    // Same version - no merge
    let src = Some(Config {
        version: "1.0".to_string(),
        features: vec!["feature2".to_string()],
    });
    option_merge_with_key(&mut dst, src, &DefaultPolicy, get_version);
    assert_eq!(dst.as_ref().unwrap().features.len(), 1);
    
    // Different version - merge
    let src = Some(Config {
        version: "2.0".to_string(),
        features: vec!["feature2".to_string()],
    });
    option_merge_with_key(&mut dst, src, &DefaultPolicy, get_version);
    assert_eq!(dst.as_ref().unwrap().version, "2.0");
    assert_eq!(dst.as_ref().unwrap().features.len(), 2);
}

#[test]
fn test_option_conditions() {
    #[derive(Clone, PartialEq, Debug)]
    struct Value {
        val: i32,
    }
    
    impl<P: deepmerge::Policy> DeepMerge<P> for Value {
        fn merge_with_policy(&mut self, other: Self, _policy: &P) {
            self.val = other.val;
        }
    }
    
    // Test Condition::Some
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_when_condition(Condition::Some);
    
    let mut dst = Some(Value { val: 42 });
    let src: Option<Value> = None;
    dst.merge_with_policy(src, &policy);
    assert_eq!(dst, Some(Value { val: 42 })); // Not merged because src is None
    
    let mut dst = Some(Value { val: 42 });
    let src = Some(Value { val: 100 });
    dst.merge_with_policy(src, &policy);
    assert_eq!(dst, Some(Value { val: 100 })); // Merged because src is Some
    
    // Test Condition::NonEmpty (same as Some for Option)
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_when_condition(Condition::NonEmpty);
    
    let mut dst = Some(Value { val: 42 });
    let src: Option<Value> = None;
    dst.merge_with_policy(src, &policy);
    assert_eq!(dst, Some(Value { val: 42 })); // Not merged
    
    // Test Condition::NonDefault (None is default for Option)
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_when_condition(Condition::NonDefault);
    
    let mut dst = Some(Value { val: 42 });
    let src: Option<Value> = None;
    dst.merge_with_policy(src, &policy);
    assert_eq!(dst, Some(Value { val: 42 })); // Not merged because None is default
}

#[test]
fn test_option_with_nested_struct() {
    #[derive(DeepMerge, Clone, PartialEq, Debug)]
    struct Inner {
        value: i32,
    }
    
    // Test merge_if_changed with nested struct
    let mut dst = Some(Inner { value: 10 });
    let src = Some(Inner { value: 5 });
    option_merge_if_changed(&mut dst, src, &DefaultPolicy);
    assert_eq!(dst, Some(Inner { value: 5 })); // Default is replace
    
    // Same value - no merge
    let mut dst = Some(Inner { value: 10 });
    let src = Some(Inner { value: 10 });
    let original = dst.clone();
    option_merge_if_changed(&mut dst, src.clone(), &DefaultPolicy);
    // Since they're equal, merge isn't called
    assert_eq!(dst, original);
}

// Example demonstrating use with derive macro
#[derive(DeepMerge, Debug, Clone, PartialEq)]
struct ConfigWithOption {
    #[merge(option = "take")]
    setting: Option<String>,
    
    #[merge(option = "or_left")]
    fallback: Option<i32>,
}

#[test]
fn test_derived_with_option() {
    let mut config = ConfigWithOption {
        setting: Some("initial".to_string()),
        fallback: None,
    };
    
    let update = ConfigWithOption {
        setting: Some("updated".to_string()),
        fallback: Some(42),
    };
    
    config.merge(update);
    
    assert_eq!(config.setting, Some("updated".to_string()));
    assert_eq!(config.fallback, Some(42)); // OrLeft fills in None with Some
}