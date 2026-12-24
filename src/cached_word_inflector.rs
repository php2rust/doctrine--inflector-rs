//! Upstream: doctrine/inflector src/CachedWordInflector.php

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::PhpString;

use crate::word_inflector::WordInflector;

/// `Doctrine\Inflector\CachedWordInflector`: each word inflected once.
#[expect(
    clippy::disallowed_types,
    reason = "shared word inflectors, as PHP shares the objects (tests give doubles)"
)]
pub struct CachedWordInflector {
    word_inflector: Arc<dyn WordInflector>,
    cache: Mutex<HashMap<Vec<u8>, PhpString>>,
}

impl CachedWordInflector {
    /// `new CachedWordInflector($wordInflector)`.
    #[expect(
        clippy::disallowed_types,
        reason = "shared word inflectors, as PHP shares the objects (tests give doubles)"
    )]
    pub fn new(word_inflector: Arc<dyn WordInflector>) -> Self {
        Self {
            word_inflector,
            cache: Mutex::new(HashMap::new()),
        }
    }
}

impl WordInflector for CachedWordInflector {
    fn inflect(&self, word: &[u8]) -> PhpString {
        // A poisoned cache is only skipped: the word is inflected again.
        if let Ok(cache) = self.cache.lock()
            && let Some(inflected) = cache.get(word)
        {
            return inflected.clone();
        }
        let inflected = self.word_inflector.inflect(word);
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(word.to_vec(), inflected.clone());
        }
        inflected
    }
}
