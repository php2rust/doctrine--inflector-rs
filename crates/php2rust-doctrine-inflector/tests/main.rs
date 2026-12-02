//! The integration tests, built as one binary: one link instead of one per
//! file. Each `tests/*.rs` file is a module; the shared helpers are
//! compiled once here.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    non_snake_case,
    reason = "test code; a panic is a test failure"
)]

mod support;

mod cached_word_inflector_test;
mod inflector_factory_test;
mod inflector_functional_test;
mod inflector_test;
mod noop_word_inflector_test;
mod rules_english_functional_test;
mod rules_esperanto_functional_test;
mod rules_french_functional_test;
mod rules_italian_functional_test;
mod rules_norwegian_bokmal_functional_test;
mod rules_pattern_test;
mod rules_patterns_test;
mod rules_portuguese_functional_test;
mod rules_ruleset_test;
mod rules_spanish_functional_test;
mod rules_substitution_test;
mod rules_substitutions_test;
mod rules_transformation_test;
mod rules_transformations_test;
mod rules_turkish_functional_test;
mod rules_word_test;
mod ruleset_inflector_test;
mod vectors;
