use deepmerge::prelude::*;

#[derive(DeepMerge, Debug)]
struct Simple {
    name: String,
}

fn main() {
    let mut a = Simple { name: "hello".to_string() };
    let b = Simple { name: " world".to_string() };
    
    // Test with default policy (should be Replace)
    a.merge_with_policy(b, &DefaultPolicy);
    println!("With DefaultPolicy: {:?}", a);
    println!("Expected: ' world' (replace behavior)");
    
    // Test with composed policy for concat
    let concat_policy = ComposedPolicy::new(DefaultPolicy)
        .with_string_merge(StringMerge::Concat);
    
    let mut a2 = Simple { name: "hello".to_string() };
    let b2 = Simple { name: " world".to_string() };
    a2.merge_with_policy(b2, &concat_policy);
    println!("With Concat Policy: {:?}", a2);
    println!("Expected: 'hello world' (concat behavior)");
}