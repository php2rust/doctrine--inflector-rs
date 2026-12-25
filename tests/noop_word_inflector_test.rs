//! NoopWordInflectorTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/NoopWordInflectorTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::{NoopWordInflector, WordInflector};

#[test]
fn testInflect() {
    let inflector = NoopWordInflector;
    assert_eq!(PhpString::from("foo"), inflector.inflect(b"foo"));
    assert_eq!(PhpString::from("bar"), inflector.inflect(b"bar"));
}
