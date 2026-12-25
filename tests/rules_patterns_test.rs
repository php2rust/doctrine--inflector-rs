//! PatternsTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/PatternsTest.php

use php2rs_doctrine_inflector::rules::{Pattern, Patterns, WordMatcher};

#[test]
fn testMatches() {
    let patterns = Patterns::new([Pattern::new("test1").unwrap()]).unwrap();

    assert!(patterns.matches(b"test1"));
    assert!(!patterns.matches(b"test2"));
}
