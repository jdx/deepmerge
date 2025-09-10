/// Demonstration of the new typed attributes functionality
/// 
/// This example shows the enhanced attribute syntax that supports:
/// 1. String literals (traditional): `string = "concat"`
/// 2. Identifiers (new): `sequence = append` 
/// 3. Path expressions (future): `string = StringMerge::ConcatWithSep(", ")`
/// 4. Condition with key extractors (future): `condition = changed, changed_by = "key_fn"`

use deepmerge::prelude::*;

fn main() {
    println!("=== Typed Attributes Demonstration ===\n");
    
    // Example 1: Traditional string literal syntax
    println!("1. Traditional String Literal Syntax:");
    demo_string_literals();
    println!();
    
    // Example 2: New identifier syntax
    println!("2. New Identifier Syntax:");
    demo_identifiers();
    println!();
    
    // Example 3: Mixed syntax
    println!("3. Mixed String Literals and Identifiers:");
    demo_mixed_syntax();
    println!();
    
    // Example 4: Complex policies with identifiers
    println!("4. Complex Multi-Policy Configuration:");
    demo_complex_policies();
    println!();
    
    // Example 5: Policy precedence with identifiers
    println!("5. Policy Precedence Rules:");
    demo_precedence();
    println!();
}

// Traditional approach with string literals
#[derive(DeepMerge, Debug, PartialEq)]
#[merge(policy(string = "concat", sequence = "append", bool = "true_wins"))]
struct TraditionalConfig {
    pub title: String,
    pub tags: Vec<String>,
    pub enabled: bool,
}

fn demo_string_literals() {
    let mut config = TraditionalConfig {
        title: "Project".to_string(),
        tags: vec!["web".to_string()],
        enabled: false,
    };
    
    let update = TraditionalConfig {
        title: " Alpha".to_string(),
        tags: vec!["api".to_string()],
        enabled: true,
    };
    
    config.merge_with_policy(update, &DefaultPolicy);
    
    println!("  Original: Project, [web], false");
    println!("  Update:   ' Alpha', [api], true");
    println!("  Result:   {}, {:?}, {} (using string literal policies)", 
             config.title, config.tags, config.enabled);
}

// Modern approach with identifiers
#[derive(DeepMerge, Debug, PartialEq)]
#[merge(policy(string = concat, sequence = append, bool = true_wins))]
struct ModernConfig {
    pub title: String,
    pub tags: Vec<String>,
    pub enabled: bool,
}

fn demo_identifiers() {
    let mut config = ModernConfig {
        title: "Project".to_string(),
        tags: vec!["web".to_string()],
        enabled: false,
    };
    
    let update = ModernConfig {
        title: " Beta".to_string(),
        tags: vec!["api".to_string()],
        enabled: true,
    };
    
    config.merge_with_policy(update, &DefaultPolicy);
    
    println!("  Original: Project, [web], false");
    println!("  Update:   ' Beta', [api], true");
    println!("  Result:   {}, {:?}, {} (using identifier policies)", 
             config.title, config.tags, config.enabled);
}

// Mixed syntax showing flexibility
#[derive(DeepMerge, Debug, PartialEq)]
#[merge(policy(
    string = "replace",         // string literal
    sequence = union,           // identifier
    bool = "true_wins",         // string literal
    number = max                // identifier
))]
struct MixedConfig {
    pub name: String,
    pub unique_items: Vec<String>,
    pub active: bool,
    pub score: i32,
}

fn demo_mixed_syntax() {
    let mut config = MixedConfig {
        name: "Original".to_string(),
        unique_items: vec!["item1".to_string()],
        active: false,
        score: 75,
    };
    
    let update = MixedConfig {
        name: "Updated".to_string(),
        unique_items: vec!["item2".to_string()],
        active: true,
        score: 90,
    };
    
    config.merge_with_policy(update, &DefaultPolicy);
    
    println!("  Original: Original, [item1], false, 75");
    println!("  Update:   Updated, [item2], true, 90");
    println!("  Result:   {}, {:?}, {}, {} (mixed syntax)", 
             config.name, config.unique_items, config.active, config.score);
}

// Complex multi-policy example
#[derive(DeepMerge, Debug, PartialEq)]
#[merge(policy(
    string = concat,
    sequence = prepend,
    bool = false_wins,
    number = sum,
    sequence_dedupe = true
))]
struct ComplexConfig {
    pub description: String,
    pub priority_list: Vec<String>,
    pub debugging: bool,
    pub total_points: i32,
}

fn demo_complex_policies() {
    let mut config = ComplexConfig {
        description: "Base functionality".to_string(),
        priority_list: vec!["critical".to_string(), "normal".to_string()],
        debugging: true,
        total_points: 100,
    };
    
    let update = ComplexConfig {
        description: " with enhancements".to_string(),
        priority_list: vec!["urgent".to_string()],
        debugging: false, // false_wins: false beats true
        total_points: 50,
    };
    
    config.merge_with_policy(update, &DefaultPolicy);
    
    println!("  Original: 'Base functionality', ['critical', 'normal'], true, 100");
    println!("  Update:   ' with enhancements', ['urgent'], false, 50");
    println!("  Result:");
    println!("    Description: '{}' (concat)", config.description);
    println!("    Priority:    {:?} (prepend)", config.priority_list);
    println!("    Debugging:   {} (false_wins)", config.debugging);
    println!("    Points:      {} (sum)", config.total_points);
}

// Precedence rules demonstration
#[derive(DeepMerge, Debug, PartialEq)]
#[merge(policy(string = concat))] // struct-level identifier policy
struct PrecedenceConfig {
    pub struct_level_field: String,
    
    #[merge(string = "keep")] // field-level string literal overrides
    pub field_level_override: String,
}

fn demo_precedence() {
    let mut config = PrecedenceConfig {
        struct_level_field: "struct".to_string(),
        field_level_override: "field".to_string(),
    };
    
    let update = PrecedenceConfig {
        struct_level_field: "level".to_string(),
        field_level_override: "level".to_string(),
    };
    
    // Caller provides replace policy (lowest precedence)
    let caller_policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::Replace);
    
    config.merge_with_policy(update, &caller_policy);
    
    println!("  Policy precedence: field-level > struct-level > caller-provided");
    println!("  Original: struct='struct', field='field'");
    println!("  Update:   struct='level', field='level'");
    println!("  Caller:   StringMerge::Replace (lowest precedence)");
    println!("  Result:");
    println!("    struct_level_field:   '{}' (struct-level 'concat' beats caller 'replace')", 
             config.struct_level_field);
    println!("    field_level_override: '{}' (field-level 'keep' beats all others)", 
             config.field_level_override);
}

/* Future syntax examples (not yet implemented but infrastructure is ready):

// Path expressions for complex policies
#[derive(DeepMerge, Debug, PartialEq)]
#[merge(policy(string = StringMerge::ConcatWithSep(", "), sequence = SequenceMerge::Union))]
struct FuturePathConfig {
    pub comma_separated_text: String,
    pub unique_items: Vec<String>,
}

// Condition policies with key extractors
#[derive(DeepMerge, Debug, PartialEq)]
#[merge(policy(condition = changed, changed_by = "extract_key"))]
struct FutureConditionConfig {
    pub conditional_field: String,
}

fn extract_key(_item: &str) -> &str {
    // Custom key extraction logic
    "key"
}

*/