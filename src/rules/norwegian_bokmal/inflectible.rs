//! Upstream: doctrine/inflector src/Rules/NorwegianBokmal/Inflectible.php

use php2rs_compatibility_tools::regex::PcreError;

use crate::rules::{Pattern, Substitution, Transformation, Word};

/// `Doctrine\Inflector\Rules\NorwegianBokmal\Inflectible`.
pub struct Inflectible;

impl Inflectible {
    /// `Inflectible::getSingular()`: the transformations from plural to singular.
    pub fn get_singular() -> Result<Vec<Transformation>, PcreError> {
        Ok(vec![
            Transformation::new(Pattern::new("/re$/i")?, "r"),
            Transformation::new(Pattern::new("/er$/i")?, ""),
        ])
    }

    /// `Inflectible::getPlural()`: the transformations from singular to plural.
    pub fn get_plural() -> Result<Vec<Transformation>, PcreError> {
        Ok(vec![
            Transformation::new(Pattern::new("/e$/i")?, "er"),
            Transformation::new(Pattern::new("/r$/i")?, "re"),
            Transformation::new(Pattern::new("/$/")?, "er"),
        ])
    }

    /// `Inflectible::getIrregular()`: the irregular singular-to-plural words.
    pub fn get_irregular() -> Vec<Substitution> {
        vec![Substitution::new(Word::new("konto"), Word::new("konti"))]
    }
}
