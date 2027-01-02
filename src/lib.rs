//! An unofficial Rust port of
//! [doctrine/inflector](https://github.com/doctrine/inflector) 2.1.1: singular
//! and plural forms in eight languages, and table, class, camel-case and URL
//! forms of words.
//!
//! ```
//! use php2rs_compatibility_tools::value::PhpString;
//! use php2rs_doctrine_inflector::{InflectorFactory, Language};
//!
//! let inflector = InflectorFactory::create()?.build()?;
//! assert_eq!(inflector.tableize(b"ModelName")?, PhpString::from("model_name"));
//! assert_eq!(inflector.classify(b"model_name"), PhpString::from("ModelName"));
//! assert_eq!(inflector.pluralize(b"person"), PhpString::from("people"));
//!
//! let french = InflectorFactory::create_for_language(Language::FRENCH)?.build()?;
//! assert_eq!(french.pluralize(b"cheval"), PhpString::from("chevaux"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/doctrine--inflector-rs/blob/main/docs/differences.md
//!
//! Doctrine source copyright (c) Doctrine Project; distributed under MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

#[cfg(doctest)]
#[doc = include_str!("../docs/port.md")]
struct ReadmeExample;

mod cached_word_inflector;
mod error;
mod generic_language_inflector_factory;
mod inflector;
mod inflector_factory;
mod language;
mod language_inflector_factory;
mod noop_word_inflector;
mod php;
pub mod rules;
mod ruleset_inflector;
mod word_inflector;

pub use cached_word_inflector::CachedWordInflector;
pub use error::InflectorError;
pub use generic_language_inflector_factory::GenericLanguageInflectorFactory;
pub use inflector::{CAPITALIZE_DELIMITERS, Inflector};
pub use inflector_factory::InflectorFactory;
pub use language::Language;
pub use language_inflector_factory::LanguageInflectorFactory;
pub use noop_word_inflector::NoopWordInflector;
pub use ruleset_inflector::RulesetInflector;
pub use word_inflector::WordInflector;
