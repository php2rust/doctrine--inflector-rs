//! CachedWordInflectorTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's; the mock is `MockWordInflector`.
//!
//! Upstream: doctrine/inflector tests/CachedWordInflectorTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the test and the code under test share the doubles, as PHPUnit shares the mocks"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::{CachedWordInflector, WordInflector};
use support::MockWordInflector;

use crate::support;

#[test]
fn testInflect() {
    let word_inflector = Arc::new(MockWordInflector::returning("in", "out"));
    let cached_word_inflector = CachedWordInflector::new(word_inflector.clone());

    assert_eq!(PhpString::from("out"), cached_word_inflector.inflect(b"in"));
    assert_eq!(PhpString::from("out"), cached_word_inflector.inflect(b"in"));
    // expects(self::once())->with('in')
    assert_eq!(vec!["in"], word_inflector.calls());
}
