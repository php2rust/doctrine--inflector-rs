//! Upstream: doctrine/inflector src/Rules/Word.php

use php2rs_compatibility_tools::value::PhpString;

/// `Doctrine\Inflector\Rules\Word`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    word: PhpString,
}

impl Word {
    /// `new Word($word)`.
    pub fn new(word: impl Into<PhpString>) -> Self {
        Self { word: word.into() }
    }

    /// The word.
    pub const fn get_word(&self) -> &PhpString {
        &self.word
    }
}
