//! SubstitutionTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/SubstitutionTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::rules::{Substitution, Word};

fn set_up() -> Substitution {
    Substitution::new(Word::new("from"), Word::new("to"))
}

#[test]
fn testGetFrom() {
    assert_eq!(&PhpString::from("from"), set_up().get_from().get_word());
}

#[test]
fn testGetTo() {
    assert_eq!(&PhpString::from("to"), set_up().get_to().get_word());
}
