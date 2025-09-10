use deepmerge::DeepMergeDefault;
use deepmerge::DeepMerge;

#[derive(Debug, Clone, PartialEq)]
struct Inner {
    value: i32,
    text: String,
}

impl DeepMerge for Inner {
    fn merge_with_policy(&mut self, other: Self, _policy: &deepmerge::DefaultPolicy) {
        self.value = other.value;
        if !other.text.is_empty() {
            self.text = other.text;
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Middle {
    inner: Option<Inner>,
    enabled: bool,
}

impl DeepMerge for Middle {
    fn merge_with_policy(&mut self, other: Self, policy: &deepmerge::DefaultPolicy) {
        self.inner.merge_with_policy(other.inner, policy);
        self.enabled = other.enabled;
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Outer {
    middle: Option<Middle>,
    name: String,
}

impl DeepMerge for Outer {
    fn merge_with_policy(&mut self, other: Self, policy: &deepmerge::DefaultPolicy) {
        self.middle.merge_with_policy(other.middle, policy);
        if !other.name.is_empty() {
            self.name = other.name;
        }
    }
}

#[test]
fn test_option_nested_deep_vs_replace() {
    // Deep merge mode
    let mut dst = Some(Inner { value: 1, text: "original".to_string() });
    let src = Some(Inner { value: 2, text: "".to_string() });
    dst.merge(src);
    // Deep merge preserves text when src is empty
    assert_eq!(dst, Some(Inner { value: 2, text: "original".to_string() }));
    
    // Replace mode (using direct assignment)
    let src = Some(Inner { value: 2, text: "".to_string() });
    let dst = src.clone();
    // Replace mode takes everything from src
    assert_eq!(dst, Some(Inner { value: 2, text: "".to_string() }));
}

#[test]
fn test_multi_level_nesting() {
    let mut dst = Outer {
        middle: Some(Middle {
            inner: Some(Inner { value: 1, text: "inner1".to_string() }),
            enabled: false,
        }),
        name: "outer1".to_string(),
    };
    
    let src = Outer {
        middle: Some(Middle {
            inner: Some(Inner { value: 2, text: "".to_string() }), // Empty text
            enabled: true,
        }),
        name: "".to_string(), // Empty name
    };
    
    dst.merge(src);
    
    // Check innermost field updated correctly
    assert_eq!(dst.middle.as_ref().unwrap().inner.as_ref().unwrap().value, 2);
    // Text preserved because src was empty
    assert_eq!(dst.middle.as_ref().unwrap().inner.as_ref().unwrap().text, "inner1");
    // Middle level updated
    assert!(dst.middle.as_ref().unwrap().enabled);
    // Outer name preserved because src was empty
    assert_eq!(dst.name, "outer1");
}

#[test]
fn test_none_to_some_propagation() {
    let mut dst = Outer {
        middle: None,
        name: "outer".to_string(),
    };
    
    let src = Outer {
        middle: Some(Middle {
            inner: Some(Inner { value: 42, text: "new".to_string() }),
            enabled: true,
        }),
        name: "replaced".to_string(),
    };
    
    dst.merge(src);
    
    // None replaced with Some
    assert!(dst.middle.is_some());
    let middle = dst.middle.unwrap();
    assert!(middle.enabled);
    assert_eq!(middle.inner.unwrap().value, 42);
    assert_eq!(dst.name, "replaced");
}

#[test]
fn test_partial_nesting_update() {
    let mut dst = Outer {
        middle: Some(Middle {
            inner: Some(Inner { value: 10, text: "keep".to_string() }),
            enabled: true,
        }),
        name: "original".to_string(),
    };
    
    let src = Outer {
        middle: Some(Middle {
            inner: None, // No inner update
            enabled: false,
        }),
        name: "updated".to_string(),
    };
    
    dst.merge(src);
    
    // Inner should be preserved (None doesn't override Some)
    assert!(dst.middle.as_ref().unwrap().inner.is_some());
    assert_eq!(dst.middle.as_ref().unwrap().inner.as_ref().unwrap().value, 10);
    assert_eq!(dst.middle.as_ref().unwrap().inner.as_ref().unwrap().text, "keep");
    // enabled should be updated
    assert!(!dst.middle.as_ref().unwrap().enabled);
    // name should be updated
    assert_eq!(dst.name, "updated");
}