//! Upstream: doctrine/inflector src/Language.php

/// `Doctrine\Inflector\Language`: the supported languages' names.
pub struct Language;

impl Language {
    /// `Language::ENGLISH`.
    pub const ENGLISH: &'static str = "english";
    /// `Language::ESPERANTO`.
    pub const ESPERANTO: &'static str = "esperanto";
    /// `Language::FRENCH`.
    pub const FRENCH: &'static str = "french";
    /// `Language::ITALIAN`.
    pub const ITALIAN: &'static str = "italian";
    /// `Language::NORWEGIAN_BOKMAL`.
    pub const NORWEGIAN_BOKMAL: &'static str = "norwegian-bokmal";
    /// `Language::PORTUGUESE`.
    pub const PORTUGUESE: &'static str = "portuguese";
    /// `Language::SPANISH`.
    pub const SPANISH: &'static str = "spanish";
    /// `Language::TURKISH`.
    pub const TURKISH: &'static str = "turkish";
}
