//! SubstitutionsTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/SubstitutionsTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::WordInflector;
use php2rs_doctrine_inflector::rules::{Substitution, Substitutions, Word};

fn set_up() -> Substitutions {
    let substitutions = [Substitution::new(Word::new("spins"), Word::new("spinor"))];
    Substitutions::new(substitutions)
}

#[test]
fn testGetFlippedSubstitutions() {
    let substitutions = set_up().get_flipped_substitutions();

    assert_eq!(PhpString::from("spins"), substitutions.inflect(b"spinor"));
}

#[test]
fn testInflect() {
    assert_eq!(PhpString::from("spinor"), set_up().inflect(b"spins"));
}
