//! RulesetTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's; `assertSame()` is `Arc::ptr_eq()`.
//!
//! Upstream: doctrine/inflector tests/Rules/RulesetTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the test and the ruleset share the rules, as PHP shares objects"
)]

use std::sync::Arc;

use php2rs_doctrine_inflector::WordInflector;
use php2rs_doctrine_inflector::rules::{
    Pattern, Patterns, Ruleset, Substitution, Substitutions, Transformation, Transformations, Word,
    WordMatcher,
};

struct TestCase {
    regular: Arc<dyn WordInflector>,
    uninflected: Arc<dyn WordMatcher>,
    irregular: Arc<dyn WordInflector>,
    ruleset: Ruleset,
}

fn set_up() -> TestCase {
    let regular: Arc<dyn WordInflector> = Arc::new(Transformations::new([Transformation::new(
        Pattern::new("test").unwrap(),
        "tests",
    )]));
    let uninflected: Arc<dyn WordMatcher> =
        Arc::new(Patterns::new([Pattern::new("uninflected").unwrap()]).unwrap());
    let irregular: Arc<dyn WordInflector> = Arc::new(Substitutions::new([Substitution::new(
        Word::new("test"),
        Word::new("tests"),
    )]));
    let ruleset = Ruleset::from_parts(regular.clone(), uninflected.clone(), irregular.clone());
    TestCase {
        regular,
        uninflected,
        irregular,
        ruleset,
    }
}

#[test]
fn testGetRegular() {
    let t = set_up();
    assert!(Arc::ptr_eq(&t.regular, t.ruleset.get_regular()));
}

#[test]
fn testGetUninflected() {
    let t = set_up();
    assert!(Arc::ptr_eq(&t.uninflected, t.ruleset.get_uninflected()));
}

#[test]
fn testGetIrregular() {
    let t = set_up();
    assert!(Arc::ptr_eq(&t.irregular, t.ruleset.get_irregular()));
}
