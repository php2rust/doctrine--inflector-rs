//! Test doubles for PHPUnit's mocks, and the upstream tests' data
//! providers as PHP 8.4.27 runs them (`tests/data/inflector.json`,
//! oracle/recorders/inflector.php).
//!
//! Upstream: none

#![allow(dead_code, reason = "each test file uses some of the helpers")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers; a panic is a test failure"
)]

use std::sync::Mutex;

use php2rs_compatibility_tools::test_support as php2rust_test_support;
use php2rs_compatibility_tools::test_support::vectors;
use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::WordInflector;
use php2rs_doctrine_inflector::rules::WordMatcher;
use serde_json::Value as Json;

pub fn data() -> &'static Json {
    php2rust_test_support::vectors!("inflector.json")
        .expect("tests/data/inflector.json (scripts/record.sh)")
}

/// `bin2hex()` output back to bytes.
pub fn hex(json: &Json) -> Vec<u8> {
    vectors::hex(json).expect("recorded hex")
}

/// The rows of a data provider, e.g. `EnglishFunctionalTest::dataSampleWords`.
pub fn provider(name: &str) -> Vec<Vec<Vec<u8>>> {
    vectors::lookup(data(), &["providers", name])
        .and_then(vectors::rows)
        .unwrap_or_else(|e| panic!("no provider {name}: {e}"))
        .iter()
        .map(|row| row.args.iter().map(hex).collect())
        .collect()
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// `$this->createMock(WordInflector::class)` (or of a class implementing
/// it): `inflect()` returns what `will_return` sets for the expected
/// argument (`with()`), else `''`, and records its calls.
#[derive(Default)]
pub struct MockWordInflector {
    with: Option<(Vec<u8>, PhpString)>,
    pub calls: Mutex<Vec<Vec<u8>>>,
}

impl MockWordInflector {
    pub fn returning(with: &str, value: &str) -> Self {
        Self {
            with: Some((with.as_bytes().to_vec(), PhpString::from(value))),
            calls: Mutex::default(),
        }
    }

    /// `expects(self::once())->...->with('in')`, `expects(self::never())`.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().iter().map(|c| text(c)).collect()
    }
}

impl WordInflector for MockWordInflector {
    fn inflect(&self, word: &[u8]) -> PhpString {
        self.calls.lock().unwrap().push(word.to_vec());
        match &self.with {
            Some((with, value)) => {
                assert_eq!(text(with), text(word), "unexpected argument");
                value.clone()
            }
            None => PhpString::default(),
        }
    }
}

/// `$this->createMock(Patterns::class)`: `matches()` returns what is set
/// (else `false`), and records its calls.
#[derive(Default)]
pub struct MockWordMatcher {
    with: Option<(Vec<u8>, bool)>,
    pub calls: Mutex<Vec<Vec<u8>>>,
}

impl MockWordMatcher {
    pub fn returning(with: &str, value: bool) -> Self {
        Self {
            with: Some((with.as_bytes().to_vec(), value)),
            calls: Mutex::default(),
        }
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().iter().map(|c| text(c)).collect()
    }
}

impl WordMatcher for MockWordMatcher {
    fn matches(&self, word: &[u8]) -> bool {
        self.calls.lock().unwrap().push(word.to_vec());
        match &self.with {
            Some((with, value)) => {
                assert_eq!(text(with), text(word), "unexpected argument");
                *value
            }
            None => false,
        }
    }
}
pub mod language_functional_test_case;
