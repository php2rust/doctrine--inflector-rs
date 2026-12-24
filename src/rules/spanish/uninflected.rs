//! Upstream: doctrine/inflector src/Rules/Spanish/Uninflected.php

use php2rs_compatibility_tools::regex::PcreError;

use crate::rules::Pattern;

/// `Doctrine\Inflector\Rules\Spanish\Uninflected`.
pub struct Uninflected;

impl Uninflected {
    /// `Uninflected::getSingular()`: the words that singularizing leaves alone.
    pub fn get_singular() -> Result<Vec<Pattern>, PcreError> {
        Self::get_default()
    }

    /// `Uninflected::getPlural()`: the words that pluralizing leaves alone.
    pub fn get_plural() -> Result<Vec<Pattern>, PcreError> {
        Self::get_default()
    }

    fn get_default() -> Result<Vec<Pattern>, PcreError> {
        Ok(vec![
            Pattern::new("lunes")?,
            Pattern::new("rompecabezas")?,
            Pattern::new("crisis")?,
        ])
    }
}
