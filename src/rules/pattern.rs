//! Upstream: doctrine/inflector src/Rules/Pattern.php

use php2rs_compatibility_tools::regex::{Pcre, PcreError};
use php2rs_compatibility_tools::value::PhpString;

/// A compiled pattern: `None` for one PHP rejects (`preg_match()` warns
/// and returns `false`).
pub fn compile(regex: &[u8]) -> Result<Option<Pcre>, PcreError> {
    match Pcre::new(regex) {
        Ok(pcre) => Ok(Some(pcre)),
        Err(PcreError::Compile(_)) => Ok(None),
        Err(error @ PcreError::Unsupported(_)) => Err(error),
    }
}

/// `Doctrine\Inflector\Rules\Pattern`.
///
/// `new()` compiles the regex at once and fails only for a pattern
/// that the regular expressions of php2rs-compatibility-tools do not support.
#[allow(clippy::struct_field_names, reason = "upstream's property names")]
#[derive(Debug, Clone)]
pub struct Pattern {
    pattern: PhpString,
    regex: PhpString,
    compiled: Option<Pcre>,
}

impl Pattern {
    /// `new Pattern($pattern)`: a pattern without delimiters becomes
    /// `/<pattern>/i`.
    pub fn new(pattern: impl Into<PhpString>) -> Result<Self, PcreError> {
        let pattern = pattern.into();

        let regex = if pattern.as_bytes().first() == Some(&b'/') {
            pattern.clone()
        } else {
            let mut regex = b"/".to_vec();
            regex.extend_from_slice(pattern.as_bytes());
            regex.extend_from_slice(b"/i");
            PhpString::from(regex)
        };
        let compiled = compile(regex.as_bytes())?;

        Ok(Self {
            pattern,
            regex,
            compiled,
        })
    }

    /// The pattern as given.
    pub const fn get_pattern(&self) -> &PhpString {
        &self.pattern
    }

    /// The regex made of the pattern.
    pub const fn get_regex(&self) -> &PhpString {
        &self.regex
    }

    /// Whether `word` matches the regex; never for a regex PHP rejects.
    pub fn matches(&self, word: &[u8]) -> bool {
        self.compiled
            .as_ref()
            .is_some_and(|regex| regex.is_match(word) == Ok(true))
    }

    pub(crate) const fn compiled(&self) -> Option<&Pcre> {
        self.compiled.as_ref()
    }
}
