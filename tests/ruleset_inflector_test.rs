//! RulesetInflectorTest.php at doctrine/inflector 46351b6812b7b6d52b82c3efa5dfb786a198ec88.
//! Names and assertions are PHPUnit's.
//!
//! Upstream: doctrine/inflector tests/RulesetInflectorTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::rules::{
    Pattern, Patterns, Ruleset, Substitution, Substitutions, Transformation, Transformations, Word,
};
use php2rs_doctrine_inflector::{RulesetInflector, WordInflector};

/// `rulesetProvider()`: the name of each data set, the two rulesets, the
/// input and what it becomes.
#[expect(
    clippy::too_many_lines,
    reason = "the data sets of upstream's provider"
)]
fn ruleset_provider() -> [(&'static str, Ruleset, Ruleset, &'static str, &'static str); 7] {
    [
        (
            "irregular uses first match",
            Ruleset::new(
                Transformations::new([]),
                Patterns::new([]).unwrap(),
                Substitutions::new([Substitution::new(Word::new("in"), Word::new("first"))]),
            ),
            Ruleset::new(
                Transformations::new([]),
                Patterns::new([]).unwrap(),
                Substitutions::new([Substitution::new(Word::new("in"), Word::new("second"))]),
            ),
            "in",
            "first",
        ),
        (
            "irregular continues if first ruleset returns original value",
            Ruleset::new(
                Transformations::new([]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            Ruleset::new(
                Transformations::new([]),
                Patterns::new([]).unwrap(),
                Substitutions::new([Substitution::new(Word::new("in"), Word::new("second"))]),
            ),
            "in",
            "second",
        ),
        (
            "uninflected skips on first match",
            Ruleset::new(
                Transformations::new([]),
                Patterns::new([Pattern::new("in").unwrap()]).unwrap(),
                Substitutions::new([]),
            ),
            Ruleset::new(
                Transformations::new([Transformation::new(
                    Pattern::new("in").unwrap(),
                    "should-not-reach",
                )]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            "in",
            "in",
        ),
        (
            "irregular is inflected even if later ruleset ignores",
            Ruleset::new(
                Transformations::new([]),
                Patterns::new([]).unwrap(),
                Substitutions::new([Substitution::new(Word::new("travel"), Word::new("travels"))]),
            ),
            Ruleset::new(
                Transformations::new([]),
                Patterns::new([Pattern::new("travel").unwrap()]).unwrap(),
                Substitutions::new([]),
            ),
            "travel",
            "travels",
        ),
        (
            "regular uses first match",
            Ruleset::new(
                Transformations::new([Transformation::new(Pattern::new("in").unwrap(), "first")]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            Ruleset::new(
                Transformations::new([Transformation::new(Pattern::new("in").unwrap(), "second")]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            "in",
            "first",
        ),
        (
            "regular continues if first ruleset returns original value",
            Ruleset::new(
                Transformations::new([Transformation::new(
                    Pattern::new("nomatch").unwrap(),
                    "first",
                )]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            Ruleset::new(
                Transformations::new([Transformation::new(Pattern::new("in").unwrap(), "second")]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            "in",
            "second",
        ),
        (
            "returns original value on no matches",
            Ruleset::new(
                Transformations::new([Transformation::new(
                    Pattern::new("nomatch").unwrap(),
                    "replaced",
                )]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            Ruleset::new(
                Transformations::new([Transformation::new(
                    Pattern::new("nomatch").unwrap(),
                    "replaced",
                )]),
                Patterns::new([]).unwrap(),
                Substitutions::new([]),
            ),
            "in",
            "in",
        ),
    ]
}

#[test]
fn testInflect() {
    for (name, first_ruleset, second_ruleset, input, expected) in ruleset_provider() {
        let inflector = RulesetInflector::new(first_ruleset, [second_ruleset]);

        assert_eq!(
            PhpString::from(expected),
            inflector.inflect(input.as_bytes()),
            "{name}"
        );
    }
}
