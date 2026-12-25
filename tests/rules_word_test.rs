//! WordTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/WordTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::rules::Word;

#[test]
fn testGetWord() {
    assert_eq!(&PhpString::from("test"), Word::new("test").get_word());
}
