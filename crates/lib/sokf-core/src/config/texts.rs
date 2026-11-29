//! This module reads sokf's own texts in layers (CONF-12): sokf's English, then
//! the files of `/.sokf/texts.d/`, in which no file takes precedence over
//! another, then `/.sokf/texts.yaml`. An entry of each layer replaces the same
//! entry of the layer below. The texts are the words of each attribution
//! label, and the module looks them up in a language.

use std::collections::BTreeMap;

use tramlines_core::text::is_language_tag;

use crate::{Error, RepoPath, RepoRoot, Result, Spanned, Yaml, grammar::squash, source, yaml};

/// `TEXTS_DIR` is the drop-in folder of the texts, relative to the
/// repository root.
const TEXTS_DIR: &str = ".sokf/texts.d";

/// `ENGLISH` holds sokf's own texts in English.
const ENGLISH: &str = include_str!("texts.yaml");

/// `LABELS` names each attribution label, whose words the entry `labels`
/// gives.
pub(crate) const LABELS: [&str; 2] = ["human", "agent"];

/// `texts_path` returns the path of the project's own file of texts.
fn texts_path() -> RepoPath {
    RepoPath::parse("/.sokf/texts.yaml").expect("literal")
}

/// `Texts` holds sokf's texts, keyed by language, as a tag in lower case, and
/// by entry, such as `labels.human`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    entries: BTreeMap<(String, String), String>,
}

impl Texts {
    /// `english` returns sokf's own English texts, without the layers of the
    /// repository.
    pub fn english() -> Texts {
        let path = RepoPath::parse("/crates/lib/sokf-core/src/config/texts.yaml").expect("literal");
        let entries = parse(&path, ENGLISH).expect("sokf's own texts parse");
        Texts {
            entries: entries
                .into_iter()
                .map(|e| ((e.language, e.entry), e.text))
                .collect(),
        }
    }

    /// `get` returns the entry `entry` of the language `language`: of the whole
    /// tag, in any case, else of the tag with its last subtags removed one at a
    /// time, down to the language alone, as the lookup of RFC 4647 does.
    // sokf-implements: CONF-12_AC-6
    pub(crate) fn get(&self, language: &str, entry: &str) -> Option<&str> {
        lookup(language)
            .into_iter()
            .find_map(|tag| self.entries.get(&(tag, entry.to_string())))
            .map(String::as_str)
    }

    /// `with` returns these texts with each entry of `text`, a file of
    /// texts, in place of the same entry.
    #[cfg(test)]
    pub(crate) fn with(mut self, text: &str) -> Texts {
        let path = RepoPath::parse("/.sokf/texts.yaml").expect("literal");
        for e in parse(&path, text).expect("the texts parse") {
            self.entries.insert((e.language, e.entry), e.text);
        }
        self
    }

    /// `label` returns the words of the label `key` in `language`, with each
    /// run of whitespace made one space, or `None` where the language has
    /// none.
    pub fn label(&self, language: &str, key: &str) -> Option<String> {
        self.squashed(language, &format!("labels.{key}"))
    }

    /// `squashed` returns the words of the entry `entry` of `language`, with
    /// each run of whitespace made one space, or `None` where they are absent
    /// or blank.
    fn squashed(&self, language: &str, entry: &str) -> Option<String> {
        self.get(language, entry)
            .map(squash)
            .filter(|w| !w.is_empty())
    }

    /// `check_labels` refuses a language in which the labels `human` and
    /// `agent` take the same words, each label's own words or else its key,
    /// or in which the words of one label are the key of the other, because a
    /// document could not tell the two apart: the engine reads a label's key
    /// as the label where no label takes it as its words. `sources` names the
    /// file of each entry that a file of the repository gives, and `written`
    /// each language tag as a file writes it.
    // sokf-implements: CONF-12_AC-10
    fn check_labels(
        &self,
        sources: &BTreeMap<(String, String), RepoPath>,
        written: &BTreeMap<String, String>,
    ) -> Result<()> {
        let tags: std::collections::BTreeSet<&str> = self
            .entries
            .keys()
            .filter(|(_, entry)| entry.starts_with("labels."))
            .map(|(tag, _)| tag.as_str())
            .collect();
        for tag in tags {
            let [human, agent] =
                LABELS.map(|key| self.label(tag, key).unwrap_or_else(|| key.to_string()));
            // The fault, and the labels whose entries hold it, the later first.
            let (fault, at): (String, &[&str]) = if human == agent {
                (
                    format!("the labels `human` and `agent` both take the words `{human}`"),
                    &["agent", "human"],
                )
            } else if human == LABELS[1] {
                (
                    format!("the label `human` takes the words `{human}`, the key of `agent`"),
                    &["human"],
                )
            } else if agent == LABELS[0] {
                (
                    format!("the label `agent` takes the words `{agent}`, the key of `human`"),
                    &["agent"],
                )
            } else {
                continue;
            };
            // The file that gave an entry that holds the fault, where a file
            // of the repository gave one.
            let file = at
                .iter()
                .find_map(|key| {
                    let entry = format!("labels.{key}");
                    lookup(tag)
                        .into_iter()
                        .find(|t| self.entries.contains_key(&(t.clone(), entry.clone())))
                        .and_then(|t| sources.get(&(t, entry)))
                })
                .cloned()
                .unwrap_or_else(texts_path);
            let tag = written.get(tag).map_or(tag, String::as_str);
            return Err(Error::config(
                file,
                format!(
                    "in `{tag}`, {fault}, so a document could not tell the two labels apart; give \
                     them other words"
                ),
            ));
        }
        Ok(())
    }
}

/// `lookup` returns the tags to try for `language`, in lower case: the whole
/// tag, then the tag less each last subtag in turn, skipping a shorter tag
/// that ends in a single-letter subtag, which only introduces an extension.
fn lookup(language: &str) -> Vec<String> {
    let lower = language.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('-').collect();
    (1..=parts.len())
        .rev()
        .filter(|&n| n == parts.len() || n == 1 || parts[n - 1].len() > 1)
        .map(|n| parts[..n].join("-"))
        .collect()
}

/// `texts_files_lenient` returns `/.sokf/texts.yaml` and each file `*.yaml`
/// at any depth below `/.sokf/texts.d/`, as `load_texts` reads them, and
/// skips each directory of the folder that can't be read, so that the files
/// of every other directory still count.
pub fn texts_files_lenient(root: &RepoRoot) -> Vec<RepoPath> {
    let mut files = super::d_folder::d_files(root, TEXTS_DIR, "yaml", true).unwrap_or_default();
    files.push(texts_path());
    files
}

/// `load_texts` reads sokf's texts: its English, then each file `*.yaml` at
/// any depth below `/.sokf/texts.d/`, then `/.sokf/texts.yaml`. An entry of
/// a later layer replaces the same entry of an earlier one. It refuses a
/// file that doesn't parse as a file of texts, and an entry that two files
/// of the folder give different texts and `/.sokf/texts.yaml` doesn't give.
// sokf-implements: CONF-12_AC-1
// sokf-implements: CONF-12_AC-2
// sokf-implements: CONF-12_AC-3
pub fn load_texts(root: &RepoRoot) -> Result<Texts> {
    let mut texts = Texts::english();
    let mut folder: BTreeMap<(String, String), (Parsed, RepoPath)> = BTreeMap::new();
    let mut clashes: Vec<(RepoPath, Parsed, RepoPath)> = Vec::new();
    for path in super::d_folder::d_files(root, TEXTS_DIR, "yaml", false)? {
        let Some(text) = source::read_optional(&path.to_fs(root))? else {
            continue;
        };
        for e in parse(&path, &text)? {
            let key = (e.language.clone(), e.entry.clone());
            match folder.get(&key) {
                Some((first, _)) if first.text == e.text => {}
                Some((_, first_path)) => clashes.push((first_path.clone(), e, path.clone())),
                None => {
                    folder.insert(key, (e, path.clone()));
                }
            }
        }
    }
    let repo_path = texts_path();
    let repo = match source::read_optional(&repo_path.to_fs(root))? {
        Some(text) => parse(&repo_path, &text)?,
        None => Vec::new(),
    };
    let settled = |e: &Parsed| {
        repo.iter()
            .any(|r| r.language == e.language && r.entry == e.entry)
    };
    if let Some((first, e, later)) = clashes.iter().find(|(_, e, _)| !settled(e)) {
        return Err(Error::config(
            later.clone(),
            format!(
                "the text `{}` of `{}` is given differently in `{first}` and `{later}` of \
                 /{TEXTS_DIR}/, and no file of the folder takes precedence; give it in `{repo_path}` \
                 to choose one",
                e.entry, e.written
            ),
        ));
    }
    let mut sources: BTreeMap<(String, String), RepoPath> = BTreeMap::new();
    let mut written: BTreeMap<String, String> = BTreeMap::new();
    for (key, (e, path)) in folder {
        sources.insert(key.clone(), path);
        written.insert(e.language, e.written);
        texts.entries.insert(key, e.text);
    }
    for e in repo {
        let key = (e.language.clone(), e.entry);
        sources.insert(key.clone(), repo_path.clone());
        written.insert(e.language, e.written);
        texts.entries.insert(key, e.text);
    }
    texts.check_labels(&sources, &written)?;
    Ok(texts)
}

/// `Parsed` is one entry of a file of texts: its language in lower case and
/// as the file writes it, the entry, and its words.
#[derive(Debug, Clone)]
struct Parsed {
    language: String,
    written: String,
    entry: String,
    text: String,
}

/// `parse` reads the file of texts `path`, whose text is `text`, as a map
/// from language tags to their entries, and refuses any other shape, a
/// language that the file gives twice, and an entry other than `labels`.
// sokf-implements: CONF-12_AC-4
// sokf-implements: CONF-12_AC-8
// sokf-implements: CONF-12_AC-11
fn parse(path: &RepoPath, text: &str) -> Result<Vec<Parsed>> {
    let fail = |line: usize, message: String| {
        Error::config(path.clone(), format!("line {line}: {message}"))
    };
    let doc = yaml::parse(text, 1).map_err(|e| Error::config(path.clone(), e.to_string()))?;
    if matches!(doc.value, Yaml::Null) {
        return Ok(Vec::new());
    }
    let Some(languages) = doc.as_map() else {
        return Err(fail(
            doc.line,
            "the file is no map from language tags to their texts".into(),
        ));
    };
    let mut out = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (tag, value) in languages {
        if !is_language_tag(&tag.value) {
            return Err(fail(
                tag.line,
                format!("`{}` is no language tag in the syntax of BCP 47", tag.value),
            ));
        }
        // A tag counts without case, so `EN` repeats `en`.
        if let Some(first) = seen.insert(tag.value.to_ascii_lowercase(), tag.line) {
            return Err(fail(
                tag.line,
                format!(
                    "`{}` gives the language of line {first} again; give each language once",
                    tag.value
                ),
            ));
        }
        for (key, value) in map_of(value, &tag.value, &fail)? {
            if key.value != "labels" {
                return Err(fail(
                    key.line,
                    format!(
                        "`{}` is no text of sokf's; a language holds `labels`",
                        key.value
                    ),
                ));
            }
            for (entry, text) in labelled(value, &fail)? {
                out.push(Parsed {
                    language: tag.value.to_ascii_lowercase(),
                    written: tag.value.clone(),
                    entry,
                    text,
                });
            }
        }
    }
    Ok(out)
}

/// `labelled` returns each entry `labels.<label>` of `value`, the map of the
/// entry `labels`, with its words. It refuses a label other than `human` and
/// `agent`, and words that no label could hold.
fn labelled(
    value: &Spanned,
    fail: &dyn Fn(usize, String) -> Error,
) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for (label, value) in map_of(value, "labels", fail)? {
        if !LABELS.contains(&label.value.as_str()) {
            return Err(fail(
                label.line,
                format!(
                    "`labels.{}` is no label of sokf's; the labels are `human` and `agent`",
                    label.value
                ),
            ));
        }
        let entry = format!("labels.{}", label.value);
        let Some(text) = value.as_str() else {
            return Err(fail(value.line, format!("`{entry}` is no string")));
        };
        label_words(text, &entry, value.line, fail)?;
        out.push((entry, text.to_string()));
    }
    Ok(out)
}

/// `label_words` refuses the words `text` of the label `entry`, at `line`,
/// where they are blank, hold a square bracket, or begin with `^`, because
/// the engine reads such words as none and takes the key in their place.
// sokf-implements: CONF-12_AC-9
fn label_words(
    text: &str,
    entry: &str,
    line: usize,
    fail: &dyn Fn(usize, String) -> Error,
) -> Result<()> {
    let words = squash(text);
    let fault = if words.is_empty() {
        "are blank"
    } else if words.contains(['[', ']']) {
        "hold a square bracket"
    } else if words.starts_with('^') {
        "begin with `^`, which marks a footnote"
    } else {
        return Ok(());
    };
    Err(fail(
        line,
        format!("the words of `{entry}` {fault}, so no label could hold them"),
    ))
}

/// `map_of` returns the entries of `value`, the value of `what`, and refuses
/// a value that isn't a map.
fn map_of<'v>(
    value: &'v Spanned,
    what: &str,
    fail: &dyn Fn(usize, String) -> Error,
) -> Result<&'v [(Spanned<String>, Spanned)]> {
    value
        .as_map()
        .ok_or_else(|| fail(value.line, format!("`{what}` is no map")))
}

#[cfg(test)]
mod tests;
