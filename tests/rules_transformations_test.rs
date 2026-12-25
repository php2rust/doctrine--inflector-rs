//! TransformationsTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/TransformationsTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::WordInflector;
use php2rs_doctrine_inflector::rules::{Pattern, Transformation, Transformations};

#[test]
fn testInflect() {
    let transformations = Transformations::new([Transformation::new(
        Pattern::new("/^(custom)$/i").unwrap(),
        r"\1izables",
    )]);

    assert_eq!(
        PhpString::from("customizables"),
        transformations.inflect(b"custom")
    );
}
