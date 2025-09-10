use deepmerge::{DeepMergeDefault, DeepMerge, DeepMergeFromDefault};
use std::collections::HashMap;

#[cfg(not(feature = "alloc"))]
compile_error!("This test requires the 'alloc' feature");

#[derive(Debug, Clone, PartialEq)]
struct TestStruct {
    number: i32,
    text: String,
    flag: bool,
    optional: Option<String>,
    list: Vec<i32>,
    map: HashMap<String, i32>,
}

impl Default for TestStruct {
    fn default() -> Self {
        Self {
            number: 0,
            text: String::new(),
            flag: false,
            optional: None,
            list: Vec::new(),
            map: HashMap::new(),
        }
    }
}

impl DeepMerge for TestStruct {
    fn merge_with_policy(&mut self, other: Self, policy: &deepmerge::DefaultPolicy) {
        self.number = other.number;
        if !other.text.is_empty() {
            self.text = other.text;
        }
        self.flag = other.flag;
        self.optional.merge_with_policy(other.optional, policy);
        self.list.merge_with_policy(other.list, policy);
        self.map.merge_with_policy(other.map, policy);
    }
}

#[test]
fn test_self_merge_no_op() {
    let mut original = TestStruct {
        number: 42,
        text: "hello".to_string(),
        flag: true,
        optional: Some("world".to_string()),
        list: vec![1, 2, 3],
        map: [("a".to_string(), 1)].into_iter().collect(),
    };
    
    let mut expected = original.clone();
    expected.list = vec![1, 2, 3, 1, 2, 3]; // Vec appends by default
    
    let copy = original.clone();
    original.merge_from(copy);
    
    // Vec appends to itself, everything else should be the same
    assert_eq!(original, expected);
}

#[test]
fn test_merge_with_defaults_preserves_values() {
    let mut dst = TestStruct {
        number: 42,
        text: "hello".to_string(),
        flag: true,
        optional: Some("world".to_string()),
        list: vec![1, 2, 3],
        map: [("a".to_string(), 1)].into_iter().collect(),
    };
    
    let src = TestStruct::default();
    dst.merge(src);
    
    // Number and flag get replaced (even with defaults)
    assert_eq!(dst.number, 0);
    assert_eq!(dst.flag, false);
    
    // Text preserved (empty string doesn't replace)
    assert_eq!(dst.text, "hello");
    
    // Optional preserved (None doesn't replace Some)
    assert_eq!(dst.optional, Some("world".to_string()));
    
    // List preserved (empty doesn't replace)
    assert_eq!(dst.list, vec![1, 2, 3]);
    
    // Map preserved (empty doesn't change existing)
    assert_eq!(dst.map.len(), 1);
    assert_eq!(dst.map.get("a"), Some(&1));
}

#[test]
fn test_merge_empties_into_defaults() {
    let mut dst = TestStruct::default();
    let src = TestStruct::default();
    
    dst.merge(src);
    
    // Everything should still be default
    assert_eq!(dst, TestStruct::default());
}

#[test]
fn test_partial_merge() {
    let mut dst = TestStruct {
        number: 1,
        text: "original".to_string(),
        flag: false,
        optional: None,
        list: vec![1],
        map: [("x".to_string(), 10)].into_iter().collect(),
    };
    
    let src = TestStruct {
        number: 2,
        text: String::new(), // Empty - won't replace
        flag: true,
        optional: Some("new".to_string()),
        list: vec![2, 3], // Non-empty - will replace
        map: [("y".to_string(), 20)].into_iter().collect(),
    };
    
    dst.merge(src);
    
    assert_eq!(dst.number, 2);
    assert_eq!(dst.text, "original"); // Preserved
    assert_eq!(dst.flag, true);
    assert_eq!(dst.optional, Some("new".to_string()));
    assert_eq!(dst.list, vec![1, 2, 3]); // Appended
    assert_eq!(dst.map.len(), 2); // Extended
    assert_eq!(dst.map.get("x"), Some(&10));
    assert_eq!(dst.map.get("y"), Some(&20));
}

// Test that large structs compile properly
#[derive(Clone)]
struct LargeStruct {
    field001: i32, field002: i32, field003: i32, field004: i32, field005: i32,
    field006: i32, field007: i32, field008: i32, field009: i32, field010: i32,
    field011: i32, field012: i32, field013: i32, field014: i32, field015: i32,
    field016: i32, field017: i32, field018: i32, field019: i32, field020: i32,
    field021: i32, field022: i32, field023: i32, field024: i32, field025: i32,
    field026: i32, field027: i32, field028: i32, field029: i32, field030: i32,
    field031: i32, field032: i32, field033: i32, field034: i32, field035: i32,
    field036: i32, field037: i32, field038: i32, field039: i32, field040: i32,
    field041: i32, field042: i32, field043: i32, field044: i32, field045: i32,
    field046: i32, field047: i32, field048: i32, field049: i32, field050: i32,
}

impl DeepMerge for LargeStruct {
    fn merge_with_policy(&mut self, other: Self, _policy: &deepmerge::DefaultPolicy) {
        self.field001 = other.field001; self.field002 = other.field002;
        self.field003 = other.field003; self.field004 = other.field004;
        self.field005 = other.field005; self.field006 = other.field006;
        self.field007 = other.field007; self.field008 = other.field008;
        self.field009 = other.field009; self.field010 = other.field010;
        self.field011 = other.field011; self.field012 = other.field012;
        self.field013 = other.field013; self.field014 = other.field014;
        self.field015 = other.field015; self.field016 = other.field016;
        self.field017 = other.field017; self.field018 = other.field018;
        self.field019 = other.field019; self.field020 = other.field020;
        self.field021 = other.field021; self.field022 = other.field022;
        self.field023 = other.field023; self.field024 = other.field024;
        self.field025 = other.field025; self.field026 = other.field026;
        self.field027 = other.field027; self.field028 = other.field028;
        self.field029 = other.field029; self.field030 = other.field030;
        self.field031 = other.field031; self.field032 = other.field032;
        self.field033 = other.field033; self.field034 = other.field034;
        self.field035 = other.field035; self.field036 = other.field036;
        self.field037 = other.field037; self.field038 = other.field038;
        self.field039 = other.field039; self.field040 = other.field040;
        self.field041 = other.field041; self.field042 = other.field042;
        self.field043 = other.field043; self.field044 = other.field044;
        self.field045 = other.field045; self.field046 = other.field046;
        self.field047 = other.field047; self.field048 = other.field048;
        self.field049 = other.field049; self.field050 = other.field050;
    }
}

#[test]
fn test_large_struct_compiles() {
    // This just ensures the large struct implementation compiles
    let mut _large = LargeStruct {
        field001: 1, field002: 2, field003: 3, field004: 4, field005: 5,
        field006: 6, field007: 7, field008: 8, field009: 9, field010: 10,
        field011: 11, field012: 12, field013: 13, field014: 14, field015: 15,
        field016: 16, field017: 17, field018: 18, field019: 19, field020: 20,
        field021: 21, field022: 22, field023: 23, field024: 24, field025: 25,
        field026: 26, field027: 27, field028: 28, field029: 29, field030: 30,
        field031: 31, field032: 32, field033: 33, field034: 34, field035: 35,
        field036: 36, field037: 37, field038: 38, field039: 39, field040: 40,
        field041: 41, field042: 42, field043: 43, field044: 44, field045: 45,
        field046: 46, field047: 47, field048: 48, field049: 49, field050: 50,
    };
    
    let other = _large.clone();
    _large.merge_from(other);
    
    assert_eq!(_large.field001, 1);
    assert_eq!(_large.field050, 50);
}