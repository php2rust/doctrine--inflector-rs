//! Upstream: doctrine/inflector src/Rules/French/Uninflected.php

use php2rs_compatibility_tools::regex::PcreError;

use crate::rules::Pattern;

/// `Doctrine\Inflector\Rules\French\Uninflected`.
pub struct Uninflected;

impl Uninflected {
    /// `Uninflected::getSingular()`: the words that singularizing leaves alone.
    pub fn get_singular() -> Result<Vec<Pattern>, PcreError> {
        let mut patterns = Self::get_default()?;

        patterns.extend([Pattern::new("bois")?, Pattern::new("mas")?]);

        Ok(patterns)
    }

    /// `Uninflected::getPlural()`: the words that pluralizing leaves alone.
    pub fn get_plural() -> Result<Vec<Pattern>, PcreError> {
        Self::get_default()
    }

    fn get_default() -> Result<Vec<Pattern>, PcreError> {
        Ok(vec![Pattern::new("")?])
    }
}
