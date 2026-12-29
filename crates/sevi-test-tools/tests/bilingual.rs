use sevi_engine::{EngineConfig, Language};
use sevi_test_tools::{Harness, prep, sim};

#[test]
fn bilingual_messages_preserve_the_authored_text_from_either_language() {
    let source =
        include_str!("../../../Tools/autoswitch/sim/corpus/bilingual.txt").replace("\r\n", "\n");
    let groups: Vec<_> = source.trim().split("\n\n").collect();
    let [starts, subjects, endings] = groups.as_slice() else {
        panic!("Expected three phrase groups");
    };
    let mut messages = Vec::new();
    for start in starts.lines() {
        for subject in subjects.lines() {
            for ending in endings.lines() {
                messages.push(format!("{start} {subject} {ending}"));
            }
        }
    }
    assert_eq!(messages.len(), 6912);
    // Derive keystrokes only. The authored messages are the independent labels.
    let prepared = prep::prepare(&[messages.join("\n")], 0.0);
    let units = sim::units(&prepared);
    let mut harness = Harness::new(EngineConfig::default());
    for language in [Language::English, Language::Vietnamese] {
        let mut expected = messages.iter();
        harness.reset(language);
        for unit in &units {
            for c in unit.keys.chars().chain(unit.separators.chars()) {
                if c == '\n' {
                    assert_eq!(&harness.text(), expected.next().unwrap(), "{language:?}");
                    harness.reset(language);
                } else {
                    harness.press(c);
                }
            }
        }
        assert!(expected.next().is_none());
    }
}
