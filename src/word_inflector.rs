//! Upstream: doctrine/inflector src/WordInflector.php

use php2rs_compatibility_tools::value::PhpString;

/// `Doctrine\Inflector\WordInflector`.
pub trait WordInflector: Send + Sync {
    /// `inflect($word)`: the inflected word.
    fn inflect(&self, word: &[u8]) -> PhpString;
}
