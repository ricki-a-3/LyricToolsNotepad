//! Spell checking tuned for lyrics.
//!
//! A word is fine if it's in the English word list (SCOWL, `data/words.txt`)
//! or the pronouncing dictionary, or if it's lyric vocabulary the syllable
//! counter already knows: slang and ad-libs (`finna`, `skrrt`), dropped g's
//! (`droppin'`), contractions on any real word (`bitch'll`, `y'all`),
//! hyphenated compounds, and short all-caps acronyms (`NYC`). Users can add
//! their own words on top.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::core::{self, gdrop_normalize, lyric_exception};
use crate::markup::{self, LineKind};
use crate::textutil::match_case;

/// SCOWL English word lists: `words.txt` (size 50) and the smaller, more
/// common `words-common.txt` (size 35), used to rank suggestions.
static WORD_LIST: &str = include_str!("../data/words.txt");
static COMMON_LIST: &str = include_str!("../data/words-common.txt");

fn word_set(list: &str) -> HashSet<String> {
    list.lines().map(str::trim).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

/// Everyday English, lowercased.
static ENGLISH: LazyLock<HashSet<String>> = LazyLock::new(|| word_set(WORD_LIST));
/// The most common English words.
static COMMON: LazyLock<HashSet<String>> = LazyLock::new(|| word_set(COMMON_LIST));

/// Rap / casual spellings that aren't in the word lists or the syllable
/// counter's slang list. Anything else, users add with "Add to dictionary".
const SLANG: &[&str] = &[
    "tho", "thru", "becuz", "bcuz", "cus", "ya", "yea", "ima", "dawg", "homie", "homies", "shawty", "shorty", "ayy",
    "aye", "brr", "brrr", "sheesh", "naw", "yup", "nope", "hmm", "mmm", "whoa", "woah", "gotcha", "ion", "opp", "opps",
    "guap", "skrt", "ight", "aight", "lowkey", "highkey", "dope", "fam", "yeet", "drip", "drippin", "trap", "trappin",
    "hood", "boujee", "bougie", "bae", "lit", "turnt", "pree", "sus", "cap", "deadass", "bussin", "slatt", "woo",
    "hunnid", "hunnids", "thang", "thangs", "kno", "lil", "yo", "ooh", "ohh", "ahh", "uh", "huh", "nah", "yah",
    "ya'll",
];

/// Words as written in lyrics, plus an optional trailing apostrophe.
static WORD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z]+(?:['\u{2019}][A-Za-z]+)*(?:-[A-Za-z]+(?:['\u{2019}][A-Za-z]+)*)*['\u{2019}]?").unwrap()
});

/// Endings that can follow an apostrophe on any real word.
const CONTRACTION_SUFFIXES: [&str; 9] = ["s", "ll", "d", "ve", "re", "m", "t", "n", "em"];

fn known(word: &str) -> bool {
    ENGLISH.contains(word) || SLANG.contains(&word) || core::is_dictionary_word(word)
}

/// Is `word` spelled acceptably for lyrics? `custom` holds the user's own
/// words (lowercase).
pub fn is_correct(word: &str, custom: &HashSet<String>) -> bool {
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() <= 1 {
        return true;
    }
    // Acronyms and shouted ad-libs: NYC, ASAP, DJ.
    if letters.len() <= 5 && letters.iter().all(|c| c.is_uppercase()) {
        return true;
    }
    let lower = word.to_lowercase().replace('\u{2019}', "'");
    let bare = lower.trim_matches('\'');
    check(bare, custom) || check(&lower, custom)
}

fn check(w: &str, custom: &HashSet<String>) -> bool {
    if w.is_empty() || known(w) || lyric_exception(w).is_some() || custom.contains(w) {
        return true;
    }
    if w.contains('-') {
        return w.split('-').filter(|p| !p.is_empty()).all(|p| check(p, custom));
    }
    if let Some(g) = gdrop_normalize(w)
        && known(&g)
    {
        return true;
    }
    if let Some((base, suffix)) = w.rsplit_once('\'')
        && CONTRACTION_SUFFIXES.contains(&suffix)
        && !base.is_empty()
    {
        return check(base, custom);
    }
    false
}

/// Byte ranges of misspelled words in one line. Section headers
/// (`[Verse 1]`, `Chorus:`) are skipped.
pub fn misspelled(line: &str, custom: &HashSet<String>) -> Vec<Range<usize>> {
    if markup::line_kind(line) == LineKind::Section {
        return Vec::new();
    }
    WORD_RE.find_iter(line).filter(|m| !is_correct(m.as_str(), custom)).map(|m| m.range()).collect()
}

/// Byte range of the word containing (or touching) byte offset `at`.
pub fn word_at(line: &str, at: usize) -> Option<Range<usize>> {
    WORD_RE.find_iter(line).find(|m| m.start() <= at && at <= m.end()).map(|m| m.range())
}

const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz'";

fn is_vowel(c: char) -> bool {
    "aeiouy".contains(c)
}

/// Letters that often stand in for each other by sound (z for s, k for c).
fn sounds_alike(a: char, b: char) -> bool {
    matches!((a, b), ('s', 'z') | ('z', 's') | ('c', 'k') | ('k', 'c') | ('c', 's') | ('s', 'c'))
}

/// Less common words rank behind common ones unless they're a clearly better
/// match; pronouncing-dictionary-only words (mostly names) rank last.
const UNCOMMON_PENALTY: u32 = 4;
const RARE_PENALTY: u32 = 12;

/// Every string one edit (delete, swap, replace, insert) away, with a cost in
/// tenths: the typos people actually make are cheap (a missed double letter,
/// two swapped letters, a vowel mix-up), so they rank first.
fn edits1(word: &str) -> Vec<(String, u32)> {
    let chars: Vec<char> = word.chars().collect();
    let n = chars.len();
    let mut out = Vec::with_capacity(n * 56 + 27);
    let join = |v: &[char]| v.iter().collect::<String>();
    for i in 0..n {
        // Deleting a doubled letter ("tattooos") is a likely fix.
        let doubled = (i > 0 && chars[i - 1] == chars[i]) || (i + 1 < n && chars[i + 1] == chars[i]);
        out.push((join(&[&chars[..i], &chars[i + 1..]].concat()), if doubled { 5 } else { 10 }));
        if i + 1 < n && chars[i] != chars[i + 1] {
            let mut swapped = chars.clone();
            swapped.swap(i, i + 1);
            out.push((join(&swapped), 6));
        }
        for c in ALPHABET.chars() {
            if c != chars[i] {
                let mut replaced = chars.clone();
                replaced[i] = c;
                let cost = if (is_vowel(c) && is_vowel(chars[i])) || sounds_alike(c, chars[i]) { 8 } else { 10 };
                out.push((join(&replaced), cost));
            }
        }
    }
    for i in 0..=n {
        for c in ALPHABET.chars() {
            let mut inserted = chars.clone();
            inserted.insert(i, c);
            // Doubling a neighbouring letter ("tatoos" -> "tattoos").
            let doubling = (i > 0 && chars[i - 1] == c) || (i < n && chars[i] == c);
            out.push((join(&inserted), if doubling { 5 } else { 10 }));
        }
    }
    out
}

/// Spelling suggestions, best first, in the word's own capitalization.
pub fn suggestions(word: &str, max: usize) -> Vec<String> {
    let lower = word.to_lowercase().replace('\u{2019}', "'");
    let bare = lower.trim_matches('\'').to_string();
    if bare.is_empty() || bare.chars().count() > 24 {
        return Vec::new();
    }
    let ok = |w: &str| !w.is_empty() && w != bare && (known(w) || lyric_exception(w).is_some());

    // Cheapest cost found for each candidate word.
    let mut best: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let near = edits1(&bare);
    for (w, cost) in &near {
        if ok(w) {
            let e = best.entry(w.clone()).or_insert(*cost);
            *e = (*e).min(*cost);
        }
    }
    if best.len() < max && bare.chars().count() <= 14 {
        for (e1, c1) in &near {
            for (e2, c2) in edits1(e1) {
                if ok(&e2) {
                    let e = best.entry(e2).or_insert(c1 + c2);
                    *e = (*e).min(c1 + c2);
                }
            }
        }
    }
    let first = bare.chars().next();
    let len = bare.chars().count() as i64;
    let mut found: Vec<(u32, String)> = best
        .into_iter()
        .map(|(w, c)| {
            let penalty = if COMMON.contains(&w) {
                0
            } else if ENGLISH.contains(&w) {
                UNCOMMON_PENALTY
            } else {
                RARE_PENALTY
            };
            (c + penalty, w)
        })
        .collect();
    found
        .sort_by_key(|(cost, w)| (*cost, w.chars().next() != first, (w.chars().count() as i64 - len).abs(), w.clone()));
    found.into_iter().take(max).map(|(_, w)| match_case(word.trim_matches(['\'', '\u{2019}']), &w)).collect()
}

/// Load the word list ahead of time (from a background thread).
pub fn warm_up() {
    let _ = (ENGLISH.len(), COMMON.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(w: &str) -> bool {
        is_correct(w, &HashSet::new())
    }

    #[test]
    fn lyric_vocabulary_is_correct() {
        for w in [
            "night",
            "Night",
            "tattoos",
            "droppin'",
            "droppin",
            "finna",
            "y'all",
            "bitch'll",
            "skrrt",
            "ain't",
            "gon",
            "NYC",
            "ice-cold",
            "dog's",
            "don\u{2019}t",
            "'cause",
            "I",
            "a",
            "comin",
            "Underneath",
        ] {
            assert!(ok(w), "{w} should be fine");
        }
    }

    #[test]
    fn typos_are_flagged() {
        for w in ["tatoos", "recieve", "untill", "throught", "becuase", "wierd"] {
            assert!(!ok(w), "{w} should be flagged");
        }
    }

    #[test]
    fn custom_words_count() {
        let custom: HashSet<String> = ["blorptastic".to_string()].into();
        assert!(!ok("blorptastic"));
        assert!(is_correct("Blorptastic", &custom));
    }

    #[test]
    fn misspelled_ranges_skip_headers() {
        let line = "Got more scrs on my hands";
        assert_eq!(misspelled(line, &HashSet::new()), vec![9..13]);
        assert!(misspelled("[Vrese 1]", &HashSet::new()).is_empty());
        assert_eq!(word_at(line, 10), Some(9..13));
    }

    #[test]
    fn suggestions_rank_real_words_first() {
        assert_eq!(suggestions("tatoos", 3)[0], "tattoos");
        assert_eq!(suggestions("recieve", 3)[0], "receive");
        assert_eq!(suggestions("Becuase", 3)[0], "Because");
        assert!(suggestions("scrs", 5).contains(&"scars".to_string()));
    }
}
