//! doctrine/inflector as PHP 8.4.27 runs it (`tests/data/inflector.json`,
//! `oracle/recorders/inflector.php`): `singularize()` and `pluralize()` of
//! 2,712 words (every provider word as given, `ucfirst()`ed and upper
//! case) in all eight languages, and `tableize()`, `classify()`,
//! `camelize()`, `capitalize()`, `seemsUtf8()`, `unaccent()` and
//! `urlize()` of 1,358 strings (accents, Greek sigma, Turkish I,
//! ISO-8859-1 bytes, invalid UTF-8, drawn strings) with PHP's exceptions;
//! `capitalize()` with ranges in its delimiters; patterns, also ones PHP
//! rejects; and custom rules, added and after a reset.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_inflector::rules::{
    Pattern, Patterns, Ruleset, Substitution, Substitutions, Transformation, Transformations, Word,
    WordMatcher,
};
use php2rs_doctrine_inflector::{InflectorError, InflectorFactory, Language, WordInflector};
use serde_json::{Value as Json, json};
use support::{data, hex, text};

use crate::support;

const LANGUAGES: [(&str, &str); 8] = [
    ("English", Language::ENGLISH),
    ("Esperanto", Language::ESPERANTO),
    ("French", Language::FRENCH),
    ("Italian", Language::ITALIAN),
    ("NorwegianBokmal", Language::NORWEGIAN_BOKMAL),
    ("Portuguese", Language::PORTUGUESE),
    ("Spanish", Language::SPANISH),
    ("Turkish", Language::TURKISH),
];

#[test]
fn words_inflect_as_php() {
    let words: Vec<Vec<u8>> = data()["words"]
        .as_array()
        .unwrap()
        .iter()
        .map(hex)
        .collect();
    assert_eq!(2712, words.len());
    for (name, language) in LANGUAGES {
        let inflector = InflectorFactory::create_for_language(language)
            .unwrap()
            .build()
            .unwrap();
        let expected = &data()["inflected"][name];
        for (i, word) in words.iter().enumerate() {
            assert_eq!(
                text(&hex(&expected["singularize"][i])),
                text(inflector.singularize(word).as_bytes()),
                "{name} singularize {:?}",
                text(word)
            );
            assert_eq!(
                text(&hex(&expected["pluralize"][i])),
                text(inflector.pluralize(word).as_bytes()),
                "{name} pluralize {:?}",
                text(word)
            );
        }
    }
}

fn encode(result: Result<PhpString, InflectorError>) -> Json {
    match result {
        Ok(s) => json!(hex_of(s.as_bytes())),
        Err(InflectorError::Thrown(thrown)) => {
            json!([thrown.class, hex_of(thrown.message.as_bytes())])
        }
        Err(InflectorError::Unsupported(error)) => json!(error.to_string()),
    }
}

fn hex_of(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

#[test]
fn strings_as_php() {
    let inflector = InflectorFactory::create().unwrap().build().unwrap();
    let strings = data()["strings"].as_array().unwrap();
    assert_eq!(1358, strings.len());
    for case in strings {
        let s = hex(&case["input"]);
        let input = format!("{:?}", text(&s));
        assert_eq!(
            case["tableize"],
            encode(inflector.tableize(&s)),
            "tableize {input}"
        );
        assert_eq!(
            case["classify"],
            encode(Ok(inflector.classify(&s))),
            "classify {input}"
        );
        assert_eq!(
            case["camelize"],
            encode(Ok(inflector.camelize(&s))),
            "camelize {input}"
        );
        assert_eq!(
            case["capitalize"],
            encode(Ok(inflector.capitalize(&s, None))),
            "capitalize {input}"
        );
        assert_eq!(
            case["capitalize_custom"],
            encode(Ok(inflector.capitalize(&s, Some(b"-_ ")))),
            "capitalize custom {input}"
        );
        assert_eq!(
            case["seems_utf8"],
            json!(inflector.seems_utf8(&s)),
            "seemsUtf8 {input}"
        );
        assert_eq!(
            case["unaccent"],
            encode(Ok(inflector.unaccent(&s))),
            "unaccent {input}"
        );
        assert_eq!(
            case["urlize"],
            encode(inflector.urlize(&s)),
            "urlize {input}"
        );
    }
}

#[test]
fn capitalize_reads_ranges_as_php() {
    let inflector = InflectorFactory::create().unwrap().build().unwrap();
    let all_bytes: Vec<u8> = (0..=255).flat_map(|byte| [0x7f, byte, b'q']).collect();
    let strings: [&[u8]; 3] = [&all_bytes, b"a-b.c d", b"banana.split"];
    let lists = data()["delimiters"].as_array().unwrap();
    assert_eq!(31, lists.len());
    for case in lists {
        let list = hex(&case["list"]);
        for (i, string) in strings.iter().enumerate() {
            assert_eq!(
                case["capitalized"][i],
                json!(hex_of(inflector.capitalize(string, Some(&list)).as_bytes())),
                "delimiters {:?}, string {i}",
                text(&list)
            );
        }
    }
}

/// A pattern PHP rejects matches nothing, and transforms any word to `""`.
#[test]
fn patterns_as_php() {
    let patterns = data()["patterns"].as_array().unwrap();
    assert_eq!(14, patterns.len());
    for case in patterns {
        let source = hex(&case["pattern"]);
        let name = text(&source);
        let pattern = Pattern::new(source).unwrap();
        let combined = Patterns::new([pattern.clone(), Pattern::new("last").unwrap()]).unwrap();
        let transformation = Transformation::new(pattern.clone(), r"[\0]");
        assert_eq!(
            text(&hex(&case["regex"])),
            text(pattern.get_regex().as_bytes())
        );
        for row in case["cases"].as_array().unwrap() {
            let word = hex(&row["word"]);
            let shown = format!("pattern {name:?}, word {:?}", text(&word));
            assert_eq!(row["matches"], json!(pattern.matches(&word)), "{shown}");
            assert_eq!(row["combined"], json!(combined.matches(&word)), "{shown}");
            assert_eq!(
                row["transformed"],
                json!(hex_of(transformation.inflect(&word).as_bytes())),
                "{shown}"
            );
        }
    }
}

fn ruleset(from: &str, to: &str, uninflected: &str) -> Ruleset {
    Ruleset::new(
        Transformations::new([Transformation::new(Pattern::new(from).unwrap(), to)]),
        Patterns::new([Pattern::new(uninflected).unwrap()]).unwrap(),
        Substitutions::new([Substitution::new(Word::new("ox"), Word::new("oxes"))]),
    )
}

#[test]
fn custom_rules_as_php() {
    for (name, reset) in [("added", false), ("reset", true)] {
        let mut factory = InflectorFactory::create().unwrap();
        factory
            .with_singular_rules(Some(ruleset("/^(foo)bars$/i", r"\1baz", "news")), reset)
            .with_singular_rules(Some(ruleset("/^(qu)uxes$/i", r"\1ux", "series")), false)
            .with_plural_rules(None, false)
            .with_plural_rules(Some(ruleset("/^(foo)baz$/i", r"\1bars", "sheep")), reset);
        let inflector = factory.build().unwrap();
        let rows = data()["custom"][name].as_array().unwrap();
        assert_eq!(11, rows.len());
        for row in rows {
            let word = hex(&row[0]);
            assert_eq!(
                text(&hex(&row[1])),
                text(inflector.singularize(&word).as_bytes()),
                "{name} singularize {:?}",
                text(&word)
            );
            assert_eq!(
                text(&hex(&row[2])),
                text(inflector.pluralize(&word).as_bytes()),
                "{name} pluralize {:?}",
                text(&word)
            );
        }
    }
}

/// `build()` with no ruleset left is PHP's `ArgumentCountError`; PHP adds
/// the calling file and line to the message.
#[test]
fn build_without_rules_is_an_argument_count_error() {
    let mut factory = InflectorFactory::create().unwrap();
    factory.with_plural_rules(None, true);
    let Err(InflectorError::Thrown(thrown)) = factory.build() else {
        panic!("expected an exception");
    };
    assert_eq!("ArgumentCountError", thrown.class);
    assert!(
        thrown
            .message
            .to_string_lossy()
            .starts_with("Too few arguments to function Doctrine\\Inflector\\RulesetInflector::__construct(), 0 passed")
    );
}
