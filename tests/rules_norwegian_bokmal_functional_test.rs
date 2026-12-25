//! NorwegianBokmalFunctionalTest.php at doctrine/inflector
//! 46351b6812b7b6d52b82c3efa5dfb786a198ec88. The provider rows are
//! upstream's, recorded by running its provider (`tests/data/inflector.json`).
//!
//! Upstream: doctrine/inflector tests/Rules/NorwegianBokmal/NorwegianBokmalFunctionalTest.php

use php2rs_doctrine_inflector::Language;
use support::language_functional_test_case::{test_inflecting_plurals, test_inflecting_singulars};

use crate::support;

#[test]
fn testInflectingSingulars() {
    test_inflecting_singulars(Language::NORWEGIAN_BOKMAL, "NorwegianBokmalFunctionalTest");
}

#[test]
fn testInflectingPlurals() {
    test_inflecting_plurals(Language::NORWEGIAN_BOKMAL, "NorwegianBokmalFunctionalTest");
}
