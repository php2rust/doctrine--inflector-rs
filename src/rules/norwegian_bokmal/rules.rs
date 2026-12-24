//! Upstream: doctrine/inflector src/Rules/NorwegianBokmal/Rules.php

use php2rs_compatibility_tools::regex::PcreError;

use super::inflectible::Inflectible;
use super::uninflected::Uninflected;
use crate::rules::{Patterns, Ruleset, Substitutions, Transformations};

/// `Doctrine\Inflector\Rules\NorwegianBokmal\Rules`.
pub struct Rules;

impl Rules {
    /// `Rules::getSingularRuleset()`: the ruleset that singularizes words.
    pub fn get_singular_ruleset() -> Result<Ruleset, PcreError> {
        Ok(Ruleset::new(
            Transformations::new(Inflectible::get_singular()?),
            Patterns::new(Uninflected::get_singular()?)?,
            Substitutions::new(Inflectible::get_irregular()).get_flipped_substitutions(),
        ))
    }

    /// `Rules::getPluralRuleset()`: the ruleset that pluralizes words.
    pub fn get_plural_ruleset() -> Result<Ruleset, PcreError> {
        Ok(Ruleset::new(
            Transformations::new(Inflectible::get_plural()?),
            Patterns::new(Uninflected::get_plural()?)?,
            Substitutions::new(Inflectible::get_irregular()),
        ))
    }
}
