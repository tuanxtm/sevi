use crate::prefs::Preferences;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
#[derive(Clone, Debug)]
struct Term {
    folded: String,
    words: Vec<String>,
    exact: BTreeSet<String>,
    weight: i32,
}
impl Term {
    fn new(text: &str, weight: i32) -> Self {
        let folded = fold(text);
        Self {
            words: folded
                .split(' ')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            exact: text
                .to_lowercase()
                .split(' ')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            folded,
            weight,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Emoji {
    pub text: String,
    pub group: usize,
    pub version: f64,
    pub name_en: String,
    pub name_vi: String,
    pub skins: Vec<String>,
    pub popularity: i32,
    terms: Vec<Term>,
}
impl Emoji {
    pub fn with_skin(&self, tone: usize) -> &str {
        if (1..=5).contains(&tone) && self.skins.len() == 5 {
            &self.skins[tone - 1]
        } else {
            &self.text
        }
    }
}
pub struct EmojiIndex {
    pub all: Vec<Emoji>,
}
impl Default for EmojiIndex {
    fn default() -> Self {
        Self::parse(include_str!("../../../App/Resources/Emoji.json"))
            .expect("checked-in emoji data")
    }
}
impl EmojiIndex {
    pub fn parse(source: &str) -> serde_json::Result<Self> {
        let rows: Vec<Vec<Value>> = serde_json::from_str(source)?;
        let mut all = vec![];
        for row in rows {
            if row.len() < 8 {
                continue;
            }
            let (Some(text), Some(group)) = (row[0].as_str(), row[1].as_u64()) else {
                continue;
            };
            let string = |i: usize| row.get(i).and_then(Value::as_str).unwrap_or("");
            let (en, vi) = (string(3), string(4));
            let mut terms = vec![];
            for name in [en, vi] {
                if !name.is_empty() {
                    terms.push(Term::new(name, 3))
                }
            }
            for keywords in [string(5), string(6)] {
                for keyword in keywords.split(" | ").filter(|s| !s.is_empty()) {
                    terms.push(Term::new(keyword, 2))
                }
            }
            for emoticon in string(9).split(' ').filter(|s| !s.is_empty()) {
                terms.push(Term::new(emoticon, 3))
            }
            all.push(Emoji {
                text: text.into(),
                group: group as usize,
                version: row[2].as_f64().unwrap_or(0.0),
                name_en: en.into(),
                name_vi: vi.into(),
                skins: row[7]
                    .as_array()
                    .map(|v| {
                        v.iter()
                            .filter_map(|s| s.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default(),
                popularity: row.get(8).and_then(Value::as_i64).unwrap_or(0) as i32,
                terms,
            });
        }
        Ok(Self { all })
    }
    pub fn search(&self, raw: &str, limit: usize, among: Option<&[usize]>) -> Vec<usize> {
        let q = raw.trim().to_lowercase();
        if q.is_empty() {
            return vec![];
        }
        let converted = convert_telex(&q);
        let mut variants = vec![q.clone()];
        if converted != q {
            variants.push(converted)
        }
        let queries: Vec<Vec<(String, String)>> = variants
            .iter()
            .map(|v| {
                v.split(' ')
                    .filter(|w| !w.is_empty())
                    .map(|w| (w.into(), fold(w)))
                    .collect()
            })
            .collect();
        let mut scored = vec![];
        let list: Vec<usize> = among
            .map(|l| l.to_vec())
            .unwrap_or_else(|| (0..self.all.len()).collect());
        for (order, &i) in list.iter().enumerate() {
            let Some(e) = self.all.get(i) else { continue };
            let best = queries
                .iter()
                .map(|q| score(q, &e.terms))
                .max()
                .unwrap_or(0);
            if best > 0 {
                scored.push((best * 2 + e.popularity, order, i))
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        scored.into_iter().take(limit).map(|(_, _, i)| i).collect()
    }
}
fn score(words: &[(String, String)], terms: &[Term]) -> i32 {
    if words.is_empty() {
        return 0;
    }
    let whole = words
        .iter()
        .map(|(_, folded)| folded.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let mut total = 0;
    for (exact, folded) in words {
        let mut best = 0;
        for term in terms {
            let name = term.weight == 3;
            let mut s = if term.folded == whole {
                if name { 100 } else { 65 }
            } else {
                0
            };
            if s == 0 {
                for w in &term.words {
                    if w.starts_with(folded) {
                        let same = w.chars().count() == folded.chars().count();
                        s = s.max(match (name, same) {
                            (true, true) => 70,
                            (false, true) => 55,
                            (true, false) => 45,
                            (false, false) => 30,
                        });
                        if same {
                            break;
                        }
                    }
                }
            }
            if s <= 0 {
                continue;
            }
            if term.exact.contains(exact) {
                s += 10
            } else if exact != folded {
                s -= 40
            }
            if name {
                s += (6 - term.words.len() as i32).max(0)
            }
            best = best.max(s)
        }
        if best <= 0 {
            return 0;
        }
        total += best
    }
    total / words.len() as i32
}
pub fn fold(text: &str) -> String {
    text.to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| {
            if c == 'đ' {
                'd'
            } else if ('\u{ff01}'..='\u{ff5e}').contains(&c) {
                char::from_u32(c as u32 - 0xfee0).unwrap()
            } else if c == '\u{3000}' {
                ' '
            } else {
                c
            }
        })
        .collect()
}
const VOWELS: &str = "aăâeêioôơuưy";
pub fn convert_telex(text: &str) -> String {
    text.split(' ')
        .map(telex_word)
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn telex_word(keys: &str) -> String {
    let mut out: Vec<char> = vec![];
    let (mut tone, mut tone_key) = (0, None);
    for k in keys.to_lowercase().chars() {
        let last = out.last().copied();
        match (k, last) {
            ('d', Some('d')) => *out.last_mut().unwrap() = 'đ',
            ('a', Some('a')) => *out.last_mut().unwrap() = 'â',
            ('e', Some('e')) => *out.last_mut().unwrap() = 'ê',
            ('o', Some('o')) => *out.last_mut().unwrap() = 'ô',
            ('w', _) => {
                let at = out.iter().rposition(|c| "aou".contains(*c));
                if let Some(i) = at.filter(|&i| {
                    out[i + 1..].iter().all(|c| !VOWELS.contains(*c)) || i == out.len() - 1
                }) {
                    let c = out[i];
                    out[i] = match c {
                        'a' => 'ă',
                        'o' => 'ơ',
                        _ => 'ư',
                    };
                    if c == 'o' && i > 0 && out[i - 1] == 'u' {
                        out[i - 1] = 'ư'
                    }
                    if c == 'u' && i + 1 < out.len() && out[i + 1] == 'o' {
                        out[i + 1] = 'ơ'
                    }
                } else {
                    out.push('ư')
                }
            }
            ('z', _) => {
                tone = 0;
                tone_key = None
            }
            _ => {
                if let Some(t) = "sfrxj"
                    .chars()
                    .position(|c| c == k)
                    .filter(|_| out.iter().any(|c| VOWELS.contains(*c)))
                {
                    if tone_key == Some(k) {
                        tone = 0;
                        tone_key = None;
                        out.push(k)
                    } else {
                        tone = t + 1;
                        tone_key = Some(k)
                    }
                } else {
                    out.push(k)
                }
            }
        }
    }
    if tone > 0 {
        let start = if out.len() > 2
            && ((out[0] == 'q' && out[1] == 'u')
                || (out[0] == 'g' && out[1] == 'i' && VOWELS.contains(out[2])))
        {
            2
        } else {
            0
        };
        let idx: Vec<usize> = out
            .iter()
            .enumerate()
            .filter(|(i, c)| *i >= start && VOWELS.contains(**c))
            .map(|(i, _)| i)
            .collect();
        if let Some(&first) = idx.first() {
            let last = *idx.last().unwrap();
            let at = if let Some(&i) = idx.iter().rev().find(|&&i| "ăâêôơư".contains(out[i]))
            {
                i
            } else if idx.len() == 1 {
                first
            } else if last < out.len() - 1 || idx.len() == 3 {
                idx[1]
            } else {
                let pair: String = [out[idx[0]], out[idx[1]]].iter().collect();
                if ["oa", "oe", "uy"].contains(&pair.as_str()) {
                    idx[1]
                } else {
                    idx[0]
                }
            };
            if let Some(group) = VOWELS.chars().position(|c| c == out[at]) {
                let marks = [
                    "áàảãạ",
                    "ắằẳẵặ",
                    "ấầẩẫậ",
                    "éèẻẽẹ",
                    "ếềểễệ",
                    "íìỉĩị",
                    "óòỏõọ",
                    "ốồổỗộ",
                    "ớờởỡợ",
                    "úùủũụ",
                    "ứừửữự",
                    "ýỳỷỹỵ",
                ];
                out[at] = marks[group].chars().nth(tone - 1).unwrap();
            }
        }
    }
    out.into_iter().collect()
}
pub const STARTER: [&str; 30] = [
    "😂", "❤️", "🥰", "😍", "😭", "👍", "🙏", "😊", "🔥", "😘", "🤣", "🥺", "😅", "🎉", "💕", "😁",
    "🙂", "😉", "🤔", "👏", "😎", "💪", "✨", "😢", "🙌", "💯", "😆", "🤗", "😴", "👌",
];
const USAGE_HISTORY: &str = "EmojiUsageHistory";
pub const FREQUENT_COUNT: usize = 30;

#[derive(Default, Serialize, Deserialize)]
pub struct EmojiUsage {
    next: usize,
    picks: BTreeMap<String, Vec<usize>>,
    ranked: Vec<String>,
}
impl EmojiUsage {
    pub fn load(prefs: &dyn Preferences) -> Self {
        if let Ok(usage) = serde_json::from_str::<Self>(&prefs.string(USAGE_HISTORY))
            && usage.next <= 1000
        {
            return usage;
        }
        let scores = match prefs.get("EmojiUsage") {
            Some(Value::String(raw)) => legacy_scores(raw.lines(), '\t'),
            Some(value) => serde_json::from_value(value).unwrap_or_default(),
            None => legacy_scores(prefs.string("EmojiRecents").split('|'), '='),
        };
        Self::from_legacy(scores)
    }

    fn from_legacy(scores: BTreeMap<String, f64>) -> Self {
        let mut scores: Vec<_> = scores
            .into_iter()
            .filter(|(_, n)| n.is_finite() && *n > 0.0)
            .collect();
        scores.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut usage = Self::default();
        for (emoji, score) in scores.iter().rev() {
            for _ in 0..score.round().clamp(1.0, 20.0) as usize {
                usage.pick(emoji);
            }
        }
        // Rounded historical scores seed the weights. Preserve the exact old order on upgrade.
        usage.ranked = scores.into_iter().map(|(emoji, _)| emoji).collect();
        usage
    }

    fn score(&self, emoji: &str) -> f64 {
        self.picks
            .get(emoji)
            .into_iter()
            .flatten()
            .filter_map(|&pick| self.next.checked_sub(pick).filter(|&age| age > 0))
            .map(|age| 1.0 / (1.0 + 0.1 * age as f64))
            .sum()
    }

    fn pick(&mut self, emoji: &str) {
        self.picks.entry(emoji.into()).or_default().push(self.next);
        self.next += 1;
        let score = self.score(emoji);
        if let Some(at) = self.ranked.iter().position(|item| item == emoji) {
            self.ranked.remove(at);
        } else if self.ranked.len() >= FREQUENT_COUNT
            && self
                .ranked
                .last()
                .is_some_and(|last| self.score(last) < score)
        {
            self.ranked.pop();
        }
        let at = self
            .ranked
            .iter()
            .position(|item| self.score(item) < score)
            .unwrap_or(self.ranked.len());
        self.ranked.insert(at, emoji.into());
        if self.next > 1000 {
            let first = self.next - 500;
            self.picks.retain(|_, picks| {
                picks.retain_mut(|pick| {
                    if let Some(age) = pick.checked_sub(first) {
                        *pick = age;
                        true
                    } else {
                        false
                    }
                });
                !picks.is_empty()
            });
            self.next -= first;
        }
    }

    pub fn record(prefs: &mut dyn Preferences, emoji: &str) -> io::Result<()> {
        if emoji.is_empty() || emoji.len() > 256 || emoji.contains(['\0', '\n', '\r']) {
            return Ok(());
        }
        let mut usage = Self::load(prefs);
        usage.pick(emoji);
        prefs.set(USAGE_HISTORY, serde_json::to_string(&usage)?.into())
    }

    pub fn frequent(&self, count: usize) -> Vec<String> {
        self.ranked
            .iter()
            .map(String::as_str)
            .chain(
                STARTER
                    .into_iter()
                    .filter(|starter| !self.ranked.iter().any(|item| item == starter)),
            )
            .take(count)
            .map(str::to_owned)
            .collect()
    }
}

fn legacy_scores<'a>(
    entries: impl Iterator<Item = &'a str>,
    separator: char,
) -> BTreeMap<String, f64> {
    entries
        .filter_map(|entry| {
            let (emoji, score) = entry.rsplit_once(separator)?;
            Some((emoji.to_owned(), score.parse().ok()?))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multilingual_search() {
        let index = EmojiIndex::default();
        for q in ["horse", "nguwaj", "ngựa", "ngua"] {
            let results = index.search(q, 10, None);
            assert!(
                results
                    .iter()
                    .any(|&i| index.all[i].text == "🐴" || index.all[i].text == "🐎"),
                "{q}"
            );
        }
        assert_eq!(convert_telex("dduwowngf nguwaj"), "đường ngựa");
    }
    #[test]
    fn frequently_used_history_and_migration() {
        use crate::prefs::MemoryPreferences;
        for (key, value) in [
            (
                "EmojiUsage",
                serde_json::json!({"💖": 9.4, "😂": 3.1, "🐎": 0.6}),
            ),
            ("EmojiUsage", Value::from("💖\t9.4\n😂\t3.1\n🐎\t0.6\n")),
            ("EmojiRecents", Value::from("💖=9.4|😂=3.1|🐎=0.6")),
        ] {
            let mut prefs = MemoryPreferences::default();
            prefs.set(key, value.clone()).unwrap();
            assert_eq!(EmojiUsage::load(&prefs).frequent(3), ["💖", "😂", "🐎"]);
            EmojiUsage::record(&mut prefs, "🍜").unwrap();
            assert_eq!(
                EmojiUsage::load(&prefs).frequent(4),
                ["💖", "😂", "🍜", "🐎"]
            );
            assert_eq!(prefs.get(key), Some(value));
        }

        let mut usage = EmojiUsage::default();
        for emoji in std::iter::repeat_n("💖", 30)
            .chain(std::iter::repeat_n("😂", 60))
            .chain(std::iter::repeat_n("🐎", 4))
        {
            usage.pick(emoji);
        }
        assert_eq!(usage.frequent(3), ["😂", "💖", "🐎"]);
        for _ in 94..1001 {
            usage.pick("😂");
        }
        assert_eq!(usage.next, 500);
        assert_eq!(usage.picks["😂"].len(), 500);
        assert!(!usage.picks.contains_key("💖"));
    }
}
