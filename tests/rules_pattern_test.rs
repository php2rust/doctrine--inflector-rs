//! PatternTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/PatternTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::rules::Pattern;

fn set_up() -> Pattern {
    Pattern::new("test").unwrap()
}

#[test]
fn testGetPattern() {
    assert_eq!(&PhpString::from("test"), set_up().get_pattern());
}

#[test]
fn testGetRegex() {
    assert_eq!(&PhpString::from("/test/i"), set_up().get_regex());
}

#[test]
fn testPatternWithExplicitRegex() {
    let pattern = Pattern::new("/test/").unwrap();

    assert_eq!(&PhpString::from("/test/"), pattern.get_regex());
}

#[test]
fn testMatches() {
    assert!(set_up().matches(b"test"));
}
