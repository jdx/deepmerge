//! Compile test for prelude functionality
//! 
//! This test verifies that the prelude provides all necessary items
//! for common usage patterns without requiring additional imports.

// Test basic prelude import
use deepmerge::prelude::*;

#[derive(DeepMerge, Clone, Debug, PartialEq)]
#[merge(policy(
    sequence = append,
    string = concat,
    map = overlay,
    bool = true_wins,
    number = sum,
    option = take
))]
struct PreludeTestConfig {
    name: String,
    items: Vec<String>,
    count: i32,
    enabled: bool,
    settings: Option<String>,
    #[cfg(feature = "std")]
    metadata: std::collections::HashMap<String, String>,
}

#[test]
fn test_prelude_basic_usage() {
    // Test that all core traits are available
    let mut config = PreludeTestConfig {
        name: "test".to_string(),
        items: vec!["a".to_string()],
        count: 1,
        enabled: false,
        settings: Some("default".to_string()),
        #[cfg(feature = "std")]
        metadata: std::collections::HashMap::new(),
    };
    
    let update = PreludeTestConfig {
        name: "_updated".to_string(),
        items: vec!["b".to_string()],
        count: 2,
        enabled: true,
        settings: None,
        #[cfg(feature = "std")]
        metadata: std::collections::HashMap::new(),
    };
    
    // Test DeepMergeDefault trait (via derive)
    config.merge(update.clone());
    assert_eq!(config.name, "test_updated");
    assert_eq!(config.items, vec!["a", "b"]);
    assert_eq!(config.count, 3);
    assert_eq!(config.enabled, true);
    
    // Test convenience functions
    let mut config2 = PreludeTestConfig {
        name: "other".to_string(),
        items: vec!["x".to_string()],
        count: 5,
        enabled: false,
        settings: Some("test".to_string()),
        #[cfg(feature = "std")]
        metadata: std::collections::HashMap::new(),
    };
    
    deep_merge(&mut config2, update.clone());
    assert_eq!(config2.name, "other_updated");
}

#[test]
fn test_prelude_with_policy() {
    // Test that policy types are available
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_sequence_merge(SequenceMerge::Prepend)
        .with_string_merge(StringMerge::Keep)
        .with_bool_merge(BoolMerge::FalseWins)
        .with_number_merge(NumberMerge::Max)
        .with_option_merge(OptionMerge::Preserve)
        .with_when_condition(Condition::NonEmpty);
    
    // For testing runtime policies, we need a struct without policy attributes
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct RuntimePolicyConfig {
        name: String,
        items: Vec<String>,
        count: i32,
        enabled: bool,
        settings: Option<String>,
    }
    
    let mut config = RuntimePolicyConfig {
        name: "original".to_string(),
        items: vec!["first".to_string()],
        count: 10,
        enabled: true,
        settings: Some("keep".to_string()),
    };
    
    let update = RuntimePolicyConfig {
        name: "new".to_string(),
        items: vec!["second".to_string()],
        count: 5,
        enabled: false,
        settings: Some("replace".to_string()),
    };
    
    // Test DeepMerge trait with custom policy
    config.merge_with_policy(update.clone(), &policy);
    assert_eq!(config.name, "original"); // Keep
    assert_eq!(config.items, vec!["second", "first"]); // Prepend
    assert_eq!(config.count, 10); // Max
    assert_eq!(config.enabled, false); // FalseWins
    assert_eq!(config.settings, Some("keep".to_string())); // Preserve
    
    // Test convenience function with policy
    let mut config2 = RuntimePolicyConfig {
        name: "test".to_string(),
        items: vec!["a".to_string()],
        count: 3,
        enabled: true,
        settings: None,
    };
    
    deep_merge_with_policy(&mut config2, update.clone(), &policy);
    assert_eq!(config2.name, "test"); // Keep
}

#[test]
fn test_prelude_merge_functions() {
    let config1 = PreludeTestConfig {
        name: "first".to_string(),
        items: vec!["a".to_string()],
        count: 1,
        enabled: false,
        settings: None,
        #[cfg(feature = "std")]
        metadata: std::collections::HashMap::new(),
    };
    
    let config2 = PreludeTestConfig {
        name: "second".to_string(),
        items: vec!["b".to_string()],
        count: 2,
        enabled: true,
        settings: Some("test".to_string()),
        #[cfg(feature = "std")]
        metadata: std::collections::HashMap::new(),
    };
    
    // Test merged function
    let result = merged(config1.clone(), config2.clone());
    assert_eq!(result.name, "firstsecond");
    assert_eq!(result.items, vec!["a", "b"]);
    assert_eq!(result.count, 3);
    
    // Test merge_ref
    let mut config3 = config1.clone();
    deep_merge_ref(&mut config3, &config2);
    assert_eq!(config3.name, "firstsecond");
    
    // Test merge with reporting
    let mut config4 = config1.clone();
    let outcome = deep_merge_reporting(&mut config4, config2.clone());
    assert!(matches!(outcome, MergeOutcome::Changed));
}

#[test]
fn test_prelude_v1_namespace() {
    // Test that v1 namespace works
    use deepmerge::prelude::v1::*;
    
    let _policy: DefaultPolicy = DefaultPolicy;
    let _composed = ComposedPolicy::new(DefaultPolicy);
    
    // Verify enums are available
    let _seq = SequenceMerge::Append;
    let _map = MapMerge::Overlay;
    let _opt = OptionMerge::Take;
    let _num = NumberMerge::Sum;
    let _bool = BoolMerge::TrueWins;
    let _str = StringMerge::Concat;
    let _cond = Condition::Always;
    let _outcome = MergeOutcome::Unchanged;
}

// Test struct for DeepMergeFrom
#[derive(Clone, Debug)]
struct SourceConfig {
    name: String,
    value: i32,
}

#[derive(DeepMerge, Clone, Debug, PartialEq)]
struct TargetConfig {
    name: String,
    value: i32,
}

impl<P: Policy> DeepMergeFrom<SourceConfig, P> for TargetConfig {
    fn merge_from_with_policy(&mut self, src: SourceConfig, policy: &P) {
        self.name.merge_with_policy(src.name, policy);
        self.value.merge_with_policy(src.value, policy);
    }
}

#[test]
fn test_prelude_merge_from() {
    let mut target = TargetConfig {
        name: "target".to_string(),
        value: 10,
    };
    
    let source = SourceConfig {
        name: "_source".to_string(),
        value: 5,
    };
    
    // Test deep_merge_from
    deep_merge_from(&mut target, source.clone());
    assert_eq!(target.name, "_source"); // String replace (default policy)
    assert_eq!(target.value, 5); // Number replace (default policy)
    
    // Test with reporting
    let mut target2 = TargetConfig {
        name: "test".to_string(),
        value: 0,
    };
    let outcome = deep_merge_from_reporting(&mut target2, source);
    assert!(matches!(outcome, MergeOutcome::Changed));
}