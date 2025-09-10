/// Tests for struct-level policy functionality

use deepmerge::{DeepMerge, DefaultPolicy, ComposedPolicy, StringMerge};

#[derive(Debug, Clone, PartialEq)]
struct SimpleConfig {
    name: String,
    version: String,
}

// Manual implementation to test that struct-level policies work when implemented
impl<P: deepmerge::Policy> DeepMerge<P> for SimpleConfig {
    fn merge_with_policy(&mut self, other: Self, policy: &P) {
        // Simple struct-level policy: just use the policy directly for all fields  
        self.name.merge_with_policy(other.name, policy);
        self.version.merge_with_policy(other.version, policy);
    }
    
    fn merge_ref(&mut self, src: &Self, policy: &P)
    where
        Self: Clone,
    {
        self.merge_with_policy(src.clone(), policy);
    }
}

#[test]
fn test_struct_level_policy_basic() {
    let mut config = SimpleConfig {
        name: "app".to_string(),
        version: "1.0".to_string(),
    };
    
    let update = SimpleConfig {
        name: "newapp".to_string(),
        version: "2.0".to_string(),
    };
    
    // Test with default policy
    config.merge_with_policy(update, &DefaultPolicy);
    
    assert_eq!(config.name, "newapp");
    assert_eq!(config.version, "2.0");
}

#[test]
fn test_struct_level_policy_with_composed() {
    let mut config = SimpleConfig {
        name: "prefix".to_string(),
        version: "1.0".to_string(),
    };
    
    let update = SimpleConfig {
        name: "suffix".to_string(),
        version: "2.0".to_string(),
    };
    
    // Test with composed policy that uses concat for strings
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::Concat);
    
    config.merge_with_policy(update, &policy);
    
    assert_eq!(config.name, "prefixsuffix");
    assert_eq!(config.version, "1.02.0");
}

#[test]
fn test_struct_level_policy_field_precedence_simulation() {
    // This test simulates how field-level precedence would work
    // by manually implementing different policies for different fields
    let mut config = SimpleConfig {
        name: "original".to_string(),
        version: "1.0".to_string(),
    };
    
    let update = SimpleConfig {
        name: "update".to_string(), 
        version: "2.0".to_string(),
    };
    
    // Simulate struct-level policy with field-level overrides
    let struct_policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::Concat);
    
    // Field without override uses struct policy
    config.name.merge_with_policy(update.name, &struct_policy);
    
    // Field with override uses field-specific policy
    let field_policy = ComposedPolicy::new(struct_policy.clone())
        .with_string_merge(StringMerge::Keep);
    config.version.merge_with_policy(update.version, &field_policy);
    
    assert_eq!(config.name, "originalupdate"); // Used concat from struct policy
    assert_eq!(config.version, "1.0"); // Used keep from field override
}

#[test] 
fn test_struct_policy_infrastructure() {
    // Test that we can create and use composed policies
    let base_policy = DefaultPolicy;
    
    let struct_policy_1 = ComposedPolicy::new(base_policy)
        .with_string_merge(StringMerge::Concat);
        
    let struct_policy_2 = ComposedPolicy::new(base_policy)
        .with_string_merge(StringMerge::Keep);
    
    // Test that policies have different behaviors
    let mut test1 = "hello".to_string();
    let mut test2 = "hello".to_string();
    
    test1.merge_with_policy("world".to_string(), &struct_policy_1);
    test2.merge_with_policy("world".to_string(), &struct_policy_2);
    
    assert_eq!(test1, "helloworld"); // concat
    assert_eq!(test2, "hello"); // keep
}