/// Integration tests for the derive macro

use deepmerge::{DeepMerge, DefaultPolicy, StringMerge, ComposedPolicy};

#[derive(DeepMerge, Debug, Clone, PartialEq)]
struct Config {
    pub name: String,
    
    #[merge(string = "concat")]
    pub description: String,
    
    pub enabled: bool,
}

#[test]
fn test_derive_macro_with_field_attributes() {
    let mut config = Config {
        name: "app".to_string(),
        description: "A great ".to_string(),
        enabled: false,
    };
    
    let update = Config {
        name: "newapp".to_string(), 
        description: "application".to_string(),
        enabled: true,
    };
    
    config.merge_with_policy(update, &DefaultPolicy);
    
    // name should be replaced (default behavior)
    assert_eq!(config.name, "newapp");
    
    // description should be concatenated (field override)
    assert_eq!(config.description, "A great application");
    
    // enabled should be replaced (default behavior)
    assert_eq!(config.enabled, true);
}

#[test]
fn test_derive_macro_with_custom_policy() {
    let mut config = Config {
        name: "prefix".to_string(),
        description: "start ".to_string(),
        enabled: false,
    };
    
    let update = Config {
        name: "suffix".to_string(),
        description: "end".to_string(),
        enabled: true,
    };
    
    // Use a policy that normally does concat for all strings
    let policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::Concat);
    
    config.merge_with_policy(update, &policy);
    
    // name should use the policy's concat behavior
    assert_eq!(config.name, "prefixsuffix");
    
    // description should still use concat (field attribute matches policy)
    assert_eq!(config.description, "start end");
    
    // enabled should be replaced
    assert_eq!(config.enabled, true);
}