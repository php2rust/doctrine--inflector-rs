//! TransformationTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/TransformationTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::WordInflector;
use php2rs_doctrine_inflector::rules::{Pattern, Transformation};

fn set_up() -> Transformation {
    Transformation::new(Pattern::new("s$").unwrap(), "")
}

#[test]
fn testGetPattern() {
    assert_eq!(&PhpString::from("s$"), set_up().get_pattern().get_pattern());
}

#[test]
fn testGetReplacement() {
    assert_eq!(&PhpString::from(""), set_up().get_replacement());
}

#[test]
fn testInflect() {
    assert_eq!(PhpString::from("test"), set_up().inflect(b"tests"));
}
