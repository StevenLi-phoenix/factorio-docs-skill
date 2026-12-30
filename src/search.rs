//! In-memory BM25F ranking. The whole index is rebuilt per run; it takes milliseconds.
use crate::api::Entry;
use rust_stemmers::{Algorithm, Stemmer};
use std::collections::{HashMap, HashSet};

/// Splits on punctuation and camelCase, lowercases and stems.
/// `LuaSpacePlatform` also yields the whole identifier, so exact names stay strong.
fn tokens(stem: &Stemmer, text: &str) -> Vec<String> {
    let mut out = vec![];
    for word in text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        let mut part = String::new();
        let mut parts = vec![];
        let mut lower_before = false;
        for c in word.chars() {
            if c.is_uppercase() && lower_before {
                parts.push(std::mem::take(&mut part));
            }
            lower_before = c.is_lowercase() || c.is_ascii_digit();
            part.extend(c.to_lowercase());
        }
        parts.push(part);
        if parts.len() > 1 {
            out.push(word.to_lowercase());
        }
        out.extend(parts.iter().map(|p| stem.stem(p).into_owned()));
    }
    out
}

/// Inheritance chain starting at `owner` itself.
fn chain<'a>(all: &'a [Entry], owner: &str) -> Vec<&'a Entry> {
    let find = |name: &str| {
        all.iter().find(|e| e.parent.is_empty() && e.kind != "global" && e.name.eq_ignore_ascii_case(name))
    };
    let mut out: Vec<&Entry> = vec![];
    let mut next = find(owner);
    while let Some(e) = next {
        if out.iter().any(|x| x.name == e.name) {
            break;
        }
        out.push(e);
        next = e.inherits.as_deref().and_then(find);
    }
    out
}

/// Entries with exactly this name, or the member `Owner.name` / `Owner:name`, own or inherited.
pub fn exact<'a>(all: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    let hits: Vec<_> = all.iter().filter(|e| same(&e.name, query)).collect();
    if !hits.is_empty() {
        return hits;
    }
    let Some(cut) = query.rfind(['.', ':']) else { return hits };
    let (owner, member) = (query[..cut].trim_end_matches(':'), &query[cut + 1..]);
    let mut owners: Vec<&str> = chain(all, owner).iter().map(|e| e.name.as_str()).collect();
    if owners.is_empty() {
        owners.push(owner);
    }
    owners
        .iter()
        .map(|o| all.iter().filter(|e| same(&e.parent, o) && same(&e.name, member)).collect::<Vec<_>>())
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

/// All members of a class, prototype or define, inherited ones included.
pub fn members<'a>(all: &'a [Entry], owner: &str, words: &str) -> Vec<&'a Entry> {
    let mut owners: Vec<&str> = chain(all, owner).iter().map(|e| e.name.as_str()).collect();
    if owners.is_empty() {
        owners.push(owner);
    }
    let words = words.to_lowercase();
    let wanted = |e: &&Entry| {
        let text = format!("{} {}", e.signature, e.body).to_lowercase();
        words.split_whitespace().all(|w| text.contains(w))
    };
    owners.iter().flat_map(|o| all.iter().filter(move |e| e.parent.eq_ignore_ascii_case(o))).filter(wanted).collect()
}

/// Ranked full-text search: exact names, then entries with every word, then the rest.
pub fn fulltext<'a>(all: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    const WEIGHTS: [f64; 4] = [10.0, 3.0, 2.0, 1.0]; // name, parent, signature, body
    const K1: f64 = 1.2;
    const B: f64 = 0.6;

    let stem = Stemmer::create(Algorithm::English);
    let mut seen = HashSet::new();
    let terms: Vec<String> = tokens(&stem, query).into_iter().filter(|t| seen.insert(t.clone())).collect();
    let slot: HashMap<&str, usize> = terms.iter().enumerate().map(|(i, t)| (t.as_str(), i)).collect();

    // counts[entry][field][term] and field lengths
    let mut docs = Vec::with_capacity(all.len());
    let mut total = [0usize; 4];
    for e in all {
        let mut counts = vec![[0usize; 4]; terms.len()];
        let mut len = [0usize; 4];
        for (f, text) in [&e.name, &e.parent, &e.signature, &e.body].into_iter().enumerate() {
            for t in tokens(&stem, text) {
                len[f] += 1;
                if let Some(&i) = slot.get(t.as_str()) {
                    counts[i][f] += 1;
                }
            }
            total[f] += len[f];
        }
        docs.push((counts, len));
    }
    let n = all.len() as f64;
    let avg = total.map(|t| (t as f64 / n).max(1.0));
    let idf: Vec<f64> = (0..terms.len())
        .map(|i| {
            let df = docs.iter().filter(|(c, _)| c[i].iter().any(|&x| x > 0)).count() as f64;
            (1.0 + (n - df + 0.5) / (df + 0.5)).ln()
        })
        .collect();

    let mut hits: Vec<(usize, f64, &Entry)> = docs
        .iter()
        .zip(all)
        .filter_map(|((counts, len), e)| {
            let mut matched = 0;
            let mut score = 0.0;
            for (i, c) in counts.iter().enumerate() {
                let tf: f64 = (0..4).map(|f| WEIGHTS[f] * c[f] as f64 / (1.0 - B + B * len[f] as f64 / avg[f])).sum();
                if tf > 0.0 {
                    matched += 1;
                    score += idf[i] * tf / (K1 + tf);
                }
            }
            (matched > 0).then_some((matched, score, e))
        })
        .collect();
    let every = terms.len();
    hits.sort_by(|a, b| ((b.0 == every), b.1).partial_cmp(&((a.0 == every), a.1)).unwrap());

    let mut out = exact(all, query.trim());
    let first: HashSet<*const Entry> = out.iter().map(|e| *e as *const _).collect();
    out.extend(hits.into_iter().map(|h| h.2).filter(|e| !first.contains(&(*e as *const _))));
    out
}
