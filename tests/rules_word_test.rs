//! WordTest.php at doctrine/inflector 6d6c96277ea252fc1304627204c3d5e6e15faa3b.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/Rules/WordTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::rules::Word;

#[test]
fn testGetWord() {
    assert_eq!(&PhpString::from("test"), Word::new("test").get_word());
}
