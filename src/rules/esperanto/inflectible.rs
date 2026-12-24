//! Upstream: doctrine/inflector src/Rules/Esperanto/Inflectible.php

use php2rs_compatibility_tools::regex::PcreError;

use crate::rules::{Pattern, Substitution, Transformation, Word};

/// `Doctrine\Inflector\Rules\Esperanto\Inflectible`.
pub struct Inflectible;

impl Inflectible {
    /// `Inflectible::getSingular()`: the transformations from plural to singular.
    pub fn get_singular() -> Result<Vec<Transformation>, PcreError> {
        Ok(vec![Transformation::new(Pattern::new("oj$")?, "o")])
    }

    /// `Inflectible::getPlural()`: the transformations from singular to plural.
    pub fn get_plural() -> Result<Vec<Transformation>, PcreError> {
        Ok(vec![Transformation::new(Pattern::new("o$")?, "oj")])
    }

    /// `Inflectible::getIrregular()`: the irregular singular-to-plural words.
    pub fn get_irregular() -> Vec<Substitution> {
        vec![Substitution::new(Word::new(""), Word::new(""))]
    }
}
