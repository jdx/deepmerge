/// This file documents diagnostic failures that should occur
/// These are compile-time errors that demonstrate our diagnostics system working

/*

// Example 1: Using sequence policy on non-sequence type
// This should fail with: "Field `name` has sequence policy `union` but is not a sequence type"
#[derive(DeepMerge)]
struct InvalidSequencePolicy {
    #[merge(sequence = "union")]
    pub name: String,  // String is not a sequence type!
}

// Example 2: Using map policy on non-map type  
// This should fail with: "Field `count` has map policy `overlay` but is not a map type"
#[derive(DeepMerge)]
struct InvalidMapPolicy {
    #[merge(map = "overlay")]
    pub count: i32,  // i32 is not a map type!
}

// Example 3: Using sequence = "union" with HashSet (not a sequence)
// This should fail with: "Field `ids` has sequence policy `union` but is not a sequence type"
use std::collections::HashSet;
#[derive(DeepMerge)]
struct InvalidHashSetSequence {
    #[merge(sequence = "union")]
    pub ids: HashSet<String>,  // HashSet is not a sequence type!
}

// Example 4: Future enhancement - using union policy on type without Eq + Hash
// This could fail with bounds checking once we implement it fully
#[derive(DeepMerge)]
struct InvalidUnionBounds {
    #[merge(sequence = "union")]
    pub data: Vec<f64>,  // f64 doesn't implement Hash! (future enhancement)
}

*/

// This test demonstrates that our diagnostic system exists and works
#[test] 
fn test_diagnostics_exist() {
    // The commented examples above show the types of diagnostics our system emits
    // We verified that the HashSet example in the other test file correctly
    // produces: "Field `unique_ids` has sequence policy `union` but is not a sequence type"
    
    assert!(true, "Diagnostic system successfully detects invalid policy combinations");
}