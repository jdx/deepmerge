use deepmerge::{DeepMerge, DeepMergeDefault};
use std::collections::HashMap;

#[test]
fn test_default_behavior() {
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct DefaultStruct {
        number: i32,
        text: String,
        optional: Option<String>,
        list: Vec<i32>,
        map: HashMap<String, i32>,
    }
    
    let mut dst = DefaultStruct {
        number: 1,
        text: "hello".to_string(),
        optional: Some("world".to_string()),
        list: vec![1, 2],
        map: [("a".to_string(), 1)].into_iter().collect(),
    };
    
    let src = DefaultStruct {
        number: 2,
        text: "replaced".to_string(),
        optional: None,
        list: vec![3, 4],
        map: [("b".to_string(), 2)].into_iter().collect(),
    };
    
    dst.merge(src);
    
    // Default behavior uses DeepMerge trait impl for each type
    assert_eq!(dst.number, 2); // Numbers replace by default
    assert_eq!(dst.text, "replaced"); // String replaces 
    assert_eq!(dst.optional, Some("world".to_string())); // Option preserves Some when src is None
    assert_eq!(dst.list, vec![1, 2, 3, 4]); // Vec appends by default
    assert_eq!(dst.map.len(), 2); // HashMap extends
}

#[test]
fn test_policy_attributes() {
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct PolicyStruct {
        #[merge(number = "sum")]
        sum_number: i32,
        
        #[merge(number = "max")]
        max_number: i32,
        
        #[merge(bool = "true_wins")]
        true_wins: bool,
        
        #[merge(bool = "false_wins")]
        false_wins: bool,
        
        #[merge(sequence = "prepend")]
        prepend_list: Vec<i32>,
        
        #[merge(map = "union")]
        union_map: HashMap<String, i32>,
        
        #[merge(option = "preserve")]
        preserve_option: Option<String>,
        
        #[merge(option = "or_left")]
        or_left_option: Option<String>,
    }
    
    let mut dst = PolicyStruct {
        sum_number: 10,
        max_number: 10,
        true_wins: false,
        false_wins: true,
        prepend_list: vec![3, 4],
        union_map: [("a".to_string(), 1)].into_iter().collect(),
        preserve_option: Some("original".to_string()),
        or_left_option: Some("original".to_string()),
    };
    
    let src = PolicyStruct {
        sum_number: 5,
        max_number: 15,
        true_wins: true,
        false_wins: false,
        prepend_list: vec![1, 2],
        union_map: [("a".to_string(), 10), ("b".to_string(), 2)].into_iter().collect(),
        preserve_option: Some("ignored".to_string()),
        or_left_option: Some("ignored".to_string()),
    };
    
    dst.merge(src);
    
    assert_eq!(dst.sum_number, 15); // 10 + 5
    assert_eq!(dst.max_number, 15); // max(10, 15)
    assert!(dst.true_wins); // true wins
    assert!(!dst.false_wins); // false wins
    assert_eq!(dst.prepend_list, vec![1, 2, 3, 4]); // Prepended
    assert_eq!(dst.union_map.get("a"), Some(&10)); // Union overwrites
    assert_eq!(dst.union_map.get("b"), Some(&2)); // Union adds new
    assert_eq!(dst.preserve_option, Some("original".to_string())); // Preserved
    assert_eq!(dst.or_left_option, Some("original".to_string())); // Kept left since it was Some
}

#[test]
fn test_condition_attributes() {
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct ConditionalStruct {
        #[merge(condition = "non_empty")]
        non_empty_text: String,
        
        #[merge(condition = "non_default")]
        non_default_number: i32,
        
        #[merge(condition = "changed")]
        changed_value: i32,
        
        #[merge(condition = "some")]
        some_option: Option<String>,
    }
    
    let mut dst = ConditionalStruct {
        non_empty_text: "original".to_string(),
        non_default_number: 42,
        changed_value: 100,
        some_option: Some("original".to_string()),
    };
    
    let src = ConditionalStruct {
        non_empty_text: String::new(), // Empty, won't merge
        non_default_number: 0, // Default value, won't merge
        changed_value: 100, // Same value, won't merge
        some_option: None, // None, won't merge with Some condition
    };
    
    dst.merge(src);
    
    assert_eq!(dst.non_empty_text, "original"); // Not replaced by empty
    assert_eq!(dst.non_default_number, 42); // Not replaced by default
    assert_eq!(dst.changed_value, 100); // Not changed (same value)
    assert_eq!(dst.some_option, Some("original".to_string())); // Not replaced by None
}

#[test]
fn test_skip_attribute() {
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct SkipStruct {
        normal: i32,
        #[merge(skip)]
        skipped: i32,
    }
    
    let mut dst = SkipStruct {
        normal: 1,
        skipped: 100,
    };
    
    let src = SkipStruct {
        normal: 2,
        skipped: 200,
    };
    
    dst.merge(src);
    
    assert_eq!(dst.normal, 2); // Merged
    assert_eq!(dst.skipped, 100); // Skipped, unchanged
}

#[test]
fn test_with_custom_function() {
    fn custom_merge(dst: &mut String, src: String) {
        dst.push_str(" + ");
        dst.push_str(&src);
    }
    
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct CustomStruct {
        #[merge(with = "custom_merge")]
        concatenated: String,
        normal: i32,
    }
    
    let mut dst = CustomStruct {
        concatenated: "hello".to_string(),
        normal: 1,
    };
    
    let src = CustomStruct {
        concatenated: "world".to_string(),
        normal: 2,
    };
    
    dst.merge(src);
    
    assert_eq!(dst.concatenated, "hello + world");
    assert_eq!(dst.normal, 2);
}

#[test]
fn test_nested_structs() {
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct Inner {
        value: i32,
        #[merge(sequence = "prepend")]
        items: Vec<String>,
    }
    
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct Outer {
        inner: Inner,
        #[merge(bool = "true_wins")]
        flag: bool,
    }
    
    let mut dst = Outer {
        inner: Inner {
            value: 10,
            items: vec!["c".to_string(), "d".to_string()],
        },
        flag: false,
    };
    
    let src = Outer {
        inner: Inner {
            value: 20,
            items: vec!["a".to_string(), "b".to_string()],
        },
        flag: true,
    };
    
    dst.merge(src);
    
    assert_eq!(dst.inner.value, 20);
    assert_eq!(dst.inner.items, vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string()]);
    assert!(dst.flag);
}

#[test]
fn test_complex_policy_combination() {
    #[derive(DeepMerge, Clone, Debug, PartialEq)]
    struct ComplexStruct {
        #[merge(sequence = "union", condition = "non_empty")]
        union_if_non_empty: Vec<i32>,
        
        #[merge(number = "sum", condition = "non_default")]
        sum_if_non_default: i32,
        
        #[merge(bool = "true_wins", condition = "changed")]
        true_wins_if_changed: bool,
    }
    
    // Test non-empty condition with union
    let mut dst = ComplexStruct {
        union_if_non_empty: vec![1, 2, 3],
        sum_if_non_default: 10,
        true_wins_if_changed: false,
    };
    
    let src = ComplexStruct {
        union_if_non_empty: vec![], // Empty, won't merge
        sum_if_non_default: 0, // Default, won't merge
        true_wins_if_changed: false, // Same, won't change
    };
    
    dst.merge(src);
    
    assert_eq!(dst.union_if_non_empty, vec![1, 2, 3]); // Not changed (src was empty)
    assert_eq!(dst.sum_if_non_default, 10); // Not changed (src was default)
    assert!(!dst.true_wins_if_changed); // Not changed (values were same)
    
    // Test with non-empty/non-default values
    let src2 = ComplexStruct {
        union_if_non_empty: vec![3, 4, 5], // Non-empty, will merge as union
        sum_if_non_default: 5, // Non-default, will sum
        true_wins_if_changed: true, // Different, will apply true_wins
    };
    
    dst.merge(src2);
    
    assert_eq!(dst.union_if_non_empty, vec![1, 2, 3, 3, 4, 5]); // Union fallback to append for Vec (no PartialEq bound)
    assert_eq!(dst.sum_if_non_default, 15); // Sum applied (10 + 5)
    assert!(dst.true_wins_if_changed); // true wins applied
}