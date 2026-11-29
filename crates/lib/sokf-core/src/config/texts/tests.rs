use super::*;

#[test]
fn a_tag_is_looked_up_without_case_and_then_without_its_last_subtags() {
    assert_eq!(lookup("de-CH-1996"), ["de-ch-1996", "de-ch", "de"]);
    assert_eq!(lookup("EN"), ["en"]);
    // A single-letter subtag only introduces an extension.
    assert_eq!(lookup("en-a-bbb"), ["en-a-bbb", "en"]);
    // The whole tag is tried first, whatever its last subtag.
    assert_eq!(lookup("de-x-a"), ["de-x-a", "de"]);
}

// sokf-tests: CONF-12_AC-6
#[test]
fn a_tag_that_ends_in_a_single_letter_takes_its_own_entry() {
    let t = Texts::default()
        .with("de-x-a: { labels: { human: Eigen } }\nde: { labels: { human: Allgemein } }\n");
    assert_eq!(t.label("de-X-A", "human").as_deref(), Some("Eigen"));
    assert_eq!(t.label("de-x-b", "human").as_deref(), Some("Allgemein"));
}

#[test]
fn sokf_english_holds_every_entry() {
    let t = Texts::english();
    // The English words of each label are its key (D-10 of issue 265).
    for label in LABELS {
        assert_eq!(t.label("en-GB", label).as_deref(), Some(label));
    }
    assert_eq!(t.label("de", "human"), None);
}

// The words of a label come in the shape of the `tramlines` command's
// `labels`, with each run of whitespace made one space, and two labels
// with the same words in one language, whose own or else whose key,
// are refused.
// sokf-tests: CONF-12_AC-9
// sokf-tests: CONF-12_AC-10
#[test]
fn the_labels_take_words_that_a_label_can_hold() {
    let t = Texts::english().with("de: { labels: { human: ' Ein  Mensch ', agent: KI } }\n");
    assert_eq!(t.label("de-AT", "human").as_deref(), Some("Ein Mensch"));
    assert_eq!(t.label("de", "agent").as_deref(), Some("KI"));
    assert!(t.check_labels(&BTreeMap::new(), &BTreeMap::new()).is_ok());
    let path = RepoPath::parse("/.sokf/texts.yaml").unwrap();
    for (text, says) in [
        ("de: { labels: { human: '' } }\n", "are blank"),
        ("de: { labels: { human: 'a]' } }\n", "hold a square bracket"),
        ("de: { labels: { agent: '^1' } }\n", "begin with `^`"),
        (
            "de: { labels: { robot: x } }\n",
            "`labels.robot` is no label",
        ),
        ("de: { labels: { human: [x] } }\n", "no string"),
    ] {
        let e = parse(&path, text).unwrap_err().to_string();
        assert!(e.contains(says), "{text:?} -> {e}");
    }
    let mut sources = BTreeMap::new();
    sources.insert(
        ("de-ch".to_string(), "labels.human".to_string()),
        path.clone(),
    );
    let clash = Texts::english()
        .with("de-CH: { labels: { human: KI } }\nde: { labels: { agent: KI, human: M } }\n");
    let mut written = BTreeMap::new();
    written.insert("de-ch".to_string(), "de-CH".to_string());
    let e = clash
        .check_labels(&sources, &written)
        .unwrap_err()
        .to_string();
    assert!(
        e.contains("in `de-CH`, the labels `human` and `agent` both take the words `KI`"),
        "{e}"
    );
    // A label without words of its own takes its key, and the words of
    // one label can't be the key of the other.
    for (text, says) in [
        (
            "fr: { labels: { human: agent } }\n",
            "both take the words `agent`",
        ),
        (
            "de: { labels: { human: agent, agent: KI } }\n",
            "in `de`, the label `human` takes the words `agent`, the key of `agent`, so a \
             document could not tell the two labels apart",
        ),
        (
            "de: { labels: { human: Mensch, agent: human } }\n",
            "in `de`, the label `agent` takes the words `human`, the key of `human`, so a \
             document could not tell the two labels apart",
        ),
    ] {
        let e = Texts::english()
            .with(text)
            .check_labels(&BTreeMap::new(), &BTreeMap::new())
            .unwrap_err()
            .to_string();
        assert!(e.contains(says), "{text:?} -> {e}");
    }
}

// sokf-tests: CONF-12_AC-4
// sokf-tests: CONF-12_AC-8
#[test]
fn a_file_of_another_shape_is_refused() {
    let path = RepoPath::parse("/.sokf/texts.yaml").unwrap();
    for (text, says) in [
        ("- de\n", "no map from language tags"),
        ("d_e: {}\n", "no language tag"),
        ("de: { labels: [x] }\n", "`labels` is no map"),
        ("de: {}\nDE: {}\n", "gives the language of line 1 again"),
        ("de: [\n", ""),
    ] {
        let e = parse(&path, text).unwrap_err().to_string();
        assert!(
            e.starts_with("/.sokf/texts.yaml: ") && e.contains(says),
            "{text:?} -> {e}"
        );
    }
    assert!(parse(&path, "").unwrap().is_empty());
}

// A file of texts that gives an entry other than `labels`, among them those
// that sokf's texts held for the scaffold and the guide of each part, stops
// the run with an error that names the file and the entry.
// sokf-tests: CONF-12_AC-11
#[test]
fn an_entry_other_than_the_labels_is_refused() {
    let path = RepoPath::parse("/.sokf/texts.d/pack.yaml").unwrap();
    for entry in [
        "title: x",
        "description: Eine Zeile.",
        "attribution: { human: Ein Mensch. }",
        "limit: { hard: 'Höchstens {count} {unit}.' }",
        "rule-unit: '`{name}` {unit}'",
        "units: { item: { one: Punkt, other: Punkte } }",
    ] {
        let name = entry.split_once(':').unwrap().0;
        let e = parse(&path, &format!("de: {{ {entry} }}\n"))
            .unwrap_err()
            .to_string();
        assert!(
            e.starts_with("/.sokf/texts.d/pack.yaml: ")
                && e.contains(&format!(
                    "`{name}` is no text of sokf's; a language holds `labels`"
                )),
            "{entry} -> {e}"
        );
    }
}

// The error on a label whose words are the other label's key names the file
// that gave those words, not the file that gave the other label's.
// sokf-tests: CONF-12_AC-10
#[test]
fn a_clash_names_the_file_of_the_faulty_entry() {
    let own = RepoPath::parse("/.sokf/texts.yaml").unwrap();
    let pack = RepoPath::parse("/.sokf/texts.d/pack.yaml").unwrap();
    let mut sources = BTreeMap::new();
    sources.insert(("de".to_string(), "labels.human".to_string()), own);
    sources.insert(("de".to_string(), "labels.agent".to_string()), pack);
    let e = Texts::english()
        .with("de: { labels: { human: agent, agent: KI } }\n")
        .check_labels(&sources, &BTreeMap::new())
        .unwrap_err()
        .to_string();
    assert!(e.starts_with("/.sokf/texts.yaml: "), "{e}");
}
