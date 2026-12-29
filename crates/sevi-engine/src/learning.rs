use crate::{Language, TelexStyle};
use std::{
    collections::VecDeque,
    hash::{BuildHasher, RandomState},
    time::{Duration, Instant},
};

const CAPACITY: usize = 64;
const WINDOW: Duration = Duration::from_secs(30 * 60);

// Per-session keyed fingerprints only. Each explicit rejection has its own expiry.
#[derive(Clone, Default)]
pub(crate) struct Learning {
    hash: RandomState,
    context: u64,
    rejections: VecDeque<(u64, Instant)>,
}

impl Learning {
    pub fn set_context(&mut self, app: &str, site: &str) {
        self.context = self.hash.hash_one((app, site));
    }

    fn fingerprint(&self, language: Language, style: TelexStyle, keys: &[u32]) -> u64 {
        self.hash
            .hash_one((self.context, language as i32, style as i32, keys))
    }

    pub fn reject(&mut self, language: Language, style: TelexStyle, keys: &[u32]) {
        if self.rejections.len() == CAPACITY {
            self.rejections.pop_front();
        }
        self.rejections
            .push_back((self.fingerprint(language, style, keys), Instant::now()));
    }

    pub fn prefers_original(&self, language: Language, style: TelexStyle, keys: &[u32]) -> bool {
        if self.rejections.len() < 2 {
            return false;
        }
        self.confirmed(self.fingerprint(language, style, keys), Instant::now)
    }

    fn confirmed(&self, id: u64, now: impl FnOnce() -> Instant) -> bool {
        self.rejections
            .iter()
            .rev()
            .filter(|(k, _)| *k == id)
            .nth(1)
            .is_some_and(|(_, time)| now().duration_since(*time) < WINDOW)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_rejections_must_be_recent_and_in_the_same_context() {
        let mut memory = Learning::default();
        let lang = Language::English;
        let style = TelexStyle::Telex;
        let keys = &[1, 2, 3];
        memory.set_context("editor", "");
        memory.reject(lang, style, keys);
        assert!(!memory.prefers_original(lang, style, keys));
        memory.reject(lang, style, keys);
        assert!(memory.prefers_original(lang, style, keys));
        assert!(!memory.prefers_original(lang.toggled(), style, keys));
        assert!(!memory.prefers_original(lang, TelexStyle::Simple1, keys));
        memory.set_context("browser", "");
        assert!(!memory.prefers_original(lang, style, keys));
        memory.set_context("editor", "");
        // Freshly booted systems may have less than a window of clock history.
        let id = memory.fingerprint(lang, style, keys);
        let expiry = memory.rejections[0].1 + WINDOW;
        memory.rejections[1].1 = expiry - Duration::from_secs(60);
        assert!(memory.confirmed(id, || expiry - Duration::from_secs(1)));
        assert!(!memory.confirmed(id, || expiry));
        for i in 0..CAPACITY {
            memory.reject(lang, style, &[i as u32]);
        }
        assert_eq!(memory.rejections.len(), CAPACITY);
        assert!(!memory.prefers_original(lang, style, keys));
    }
}
