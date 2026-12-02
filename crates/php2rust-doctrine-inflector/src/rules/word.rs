//! Upstream: doctrine/inflector src/Rules/Word.php

use php_value::PhpString;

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
    pub fn get_word(&self) -> &PhpString {
        &self.word
    }
}
