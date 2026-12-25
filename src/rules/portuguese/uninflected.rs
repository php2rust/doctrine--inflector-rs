//! Upstream: doctrine/inflector src/Rules/Portuguese/Uninflected.php

use php2rs_compatibility_tools::regex::PcreError;

use crate::rules::Pattern;

/// `Doctrine\Inflector\Rules\Portuguese\Uninflected`.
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
            Pattern::new("atlas")?,
            Pattern::new("bate-papo")?,
            Pattern::new("cais")?,
            Pattern::new("fênix")?,
            Pattern::new("guarda-chuva")?,
            Pattern::new("guarda-roupa")?,
            Pattern::new("lápis")?,
            Pattern::new("oásis")?,
            Pattern::new("ônibus")?,
            Pattern::new("ônus")?,
            Pattern::new("pára-brisa")?,
            Pattern::new("pára-choque")?,
            Pattern::new("pires")?,
            Pattern::new("porta-malas")?,
            Pattern::new("porta-voz")?,
            Pattern::new("sem-terra")?,
            Pattern::new("tênis")?,
            Pattern::new("tórax")?,
            Pattern::new("vírus")?,
        ])
    }
}
