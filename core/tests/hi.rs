//! The HI removal (D66), with the cases of the old app's tests (`remove-text-hi.test.ts`,
//! `remove-text-hi-options.test.ts`): every rule on its own from "all off", so a passing test
//! shows that rule alone does what its text in the settings says.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use muxo_core::subtitles::hi::{HiRules, remove_from_srt, remove_from_text};
use muxo_core::subtitles::srt;

fn off() -> HiRules {
    HiRules {
        between_square: false,
        between_round: false,
        between_curly: false,
        between_question: false,
        custom_pair: false,
        custom_open: String::new(),
        custom_close: String::new(),
        only_separate_line: false,
        before_colon: false,
        colon_only_uppercase: false,
        colon_only_separate_line: false,
        uppercase_lines: false,
        contains: false,
        contains_fragments: String::new(),
        only_music_symbols: false,
        drop_empty_cues: false,
        drop_music_only_cues: false,
    }
}

fn hi(rules: &HiRules, input: &str) -> String {
    remove_from_text(input, rules)
}

#[test]
fn all_off_changes_nothing() {
    for input in [
        "[door creaks] Hello there.",
        "{door creaks} Hello there.",
        "(sighs) Hello there.",
        "?music?",
        "#noise# Hello there.",
        "JOHN: Hello there.",
        "JOHN:\nHi there.",
        "Hello.\nSCREAMING",
        "Hello.\n# singing",
        "♪",
        "<i>♪</i>",
        "♪\n♪",
        "♫ ♫",
    ] {
        assert_eq!(hi(&off(), input), input, "{input:?}");
    }
}

#[test]
fn the_defaults_remove_bracketed_sounds() {
    let out = hi(&HiRules::default(), "[door creaks] Hello there.");
    assert!(
        !out.contains("[door creaks]") && out.contains("Hello"),
        "{out}"
    );
    let srt = "1\n00:00:01,000 --> 00:00:04,000\n[noise] Line one.\n\n";
    let out = remove_from_srt(srt, &HiRules::default());
    assert!(
        out.contains("Line one") && !out.contains("[noise]"),
        "{out}"
    );
}

#[test]
fn square_brackets() {
    let on = HiRules {
        between_square: true,
        ..off()
    };
    assert_eq!(hi(&on, "[door creaks] Hello there."), "Hello there.");
    assert_eq!(hi(&on, "Hello [laughs] there."), "Hello there.");
    assert_eq!(hi(&on, "[door creaks]\nHello there."), "Hello there.");
    assert_eq!(hi(&on, "[door creaks]"), "");
    assert_eq!(hi(&on, "(sighs) {hums} Hello."), "(sighs) {hums} Hello.");
    assert_eq!(hi(&on, "- [sighs]\n- Hello."), "Hello.");
    assert_eq!(hi(&on, "<i>[sighs]</i> Hello."), "Hello.");
}

#[test]
fn curly_brackets() {
    let on = HiRules {
        between_curly: true,
        ..off()
    };
    assert_eq!(hi(&on, "{door creaks} Hello there."), "Hello there.");
    assert_eq!(hi(&on, "{door creaks}"), "");
    assert_eq!(hi(&on, "[sighs] Hello."), "[sighs] Hello.");
}

#[test]
fn parentheses() {
    let on = HiRules {
        between_round: true,
        ..off()
    };
    assert_eq!(hi(&on, "(sighs) Hello there."), "Hello there.");
    assert_eq!(hi(&on, "Hello (sighs) there."), "Hello there.");
    assert_eq!(hi(&on, "(sighs)"), "");
    assert_eq!(hi(&on, "[sighs] (laughs) Hello."), "[sighs] Hello.");
}

#[test]
fn question_marks() {
    let on = HiRules {
        between_question: true,
        ..off()
    };
    assert_eq!(hi(&on, "?music?"), "");
    assert_eq!(
        hi(&on, "Are you there? Who is it?"),
        "Are you there? Who is it?"
    );
    // Only the whole text, not a part of it.
    assert_eq!(hi(&on, "?music? Hello there."), "?music? Hello there.");
}

#[test]
fn a_custom_pair() {
    let pair = |open: &str, close: &str| HiRules {
        custom_pair: true,
        custom_open: open.to_owned(),
        custom_close: close.to_owned(),
        ..off()
    };
    let hash = pair("#", "#");
    assert_eq!(hi(&hash, "#noise# Hello there."), "Hello there.");
    assert_eq!(hi(&hash, "Hello #noise# there."), "Hello there.");
    assert_eq!(hi(&hash, "#noise#"), "");
    assert_eq!(
        hi(&pair("~~", "~~"), "~~noise~~ Hello there."),
        "Hello there."
    );
    assert_eq!(
        hi(&pair("♪", "♪"), "Hello ♪ la la ♪ there."),
        "Hello there."
    );
    let switched_off = HiRules {
        custom_pair: false,
        ..hash.clone()
    };
    assert_eq!(
        hi(&switched_off, "Hello #noise# there."),
        "Hello #noise# there."
    );
    assert_eq!(hi(&pair("#", ""), "#noise# Hello."), "#noise# Hello.");
}

#[test]
fn only_separate_lines() {
    let sq = HiRules {
        between_square: true,
        only_separate_line: true,
        ..off()
    };
    assert_eq!(
        hi(&sq, "[door creaks] Hello there."),
        "[door creaks] Hello there."
    );
    assert_eq!(hi(&sq, "Hello [laughs] there."), "Hello [laughs] there.");
    assert_eq!(hi(&sq, "Hello there. [laughs]"), "Hello there. [laughs]");
    assert_eq!(hi(&sq, "[door creaks]\nHello there."), "Hello there.");
    assert_eq!(hi(&sq, "Hello.\n[sighs]"), "Hello.");
    let round = HiRules {
        between_round: true,
        only_separate_line: true,
        ..off()
    };
    assert_eq!(hi(&round, "(sighs) Hello."), "(sighs) Hello.");
    assert_eq!(hi(&round, "(sighs)\nHello."), "Hello.");
    let curly = HiRules {
        between_curly: true,
        only_separate_line: true,
        ..off()
    };
    assert_eq!(hi(&curly, "{sighs} Hello."), "{sighs} Hello.");
    assert_eq!(hi(&curly, "{sighs}\nHello."), "Hello.");
    let without = HiRules {
        between_square: true,
        ..off()
    };
    assert_eq!(hi(&without, "Hello there. [laughs]"), "Hello there.");
}

#[test]
fn text_before_a_colon() {
    let on = HiRules {
        before_colon: true,
        ..off()
    };
    assert_eq!(hi(&on, "JOHN: Hello there."), "Hello there.");
    assert_eq!(hi(&on, "John: Hello there."), "Hello there.");
    assert_eq!(hi(&on, "- JOHN: Hello.\n- MARY: Hi."), "Hello.\nHi.");
    assert_eq!(hi(&on, "Hello.\nJOHN: Hi there."), "Hello.\nHi there.");
    assert_eq!(
        hi(&on, "Meet me at 10:30 tonight."),
        "Meet me at 10:30 tonight."
    );
    assert_eq!(
        hi(&on, "Go to http://x.org now."),
        "Go to http://x.org now."
    );
    let only_upper_alone = HiRules {
        colon_only_uppercase: true,
        ..off()
    };
    assert_eq!(hi(&only_upper_alone, "JOHN: Hello."), "JOHN: Hello.");
}

#[test]
fn colon_only_if_uppercase() {
    let on = HiRules {
        before_colon: true,
        colon_only_uppercase: true,
        ..off()
    };
    assert_eq!(hi(&on, "JOHN: Hello there."), "Hello there.");
    assert_eq!(hi(&on, "John: Hello there."), "John: Hello there.");
    assert_eq!(
        hi(&on, "Go to http://x.org now."),
        "Go to http://x.org now."
    );
}

#[test]
fn colon_only_on_a_separate_line() {
    let colon = HiRules {
        before_colon: true,
        ..off()
    };
    let sep = HiRules {
        colon_only_separate_line: true,
        ..colon.clone()
    };
    assert_eq!(hi(&sep, "JOHN:\nHi there."), "Hi there.");
    assert_eq!(hi(&sep, "JOHN: Hello there."), "JOHN: Hello there.");
    assert_eq!(
        hi(&sep, "Hello.\nJOHN: Hi there."),
        "Hello.\nJOHN: Hi there."
    );
    let sep_upper = HiRules {
        colon_only_uppercase: true,
        ..sep.clone()
    };
    assert_eq!(hi(&sep_upper, "John:\nHi there."), "John:\nHi there.");
    assert_eq!(hi(&colon, "JOHN:\nHi there."), "Hi there.");
    assert_eq!(
        hi(&sep, "And then he said:\nHi there."),
        "And then he said:\nHi there."
    );
    let alone = HiRules {
        colon_only_separate_line: true,
        ..off()
    };
    assert_eq!(hi(&alone, "JOHN:\nHi there."), "JOHN:\nHi there.");
}

#[test]
fn uppercase_lines() {
    let on = HiRules {
        uppercase_lines: true,
        ..off()
    };
    assert_eq!(hi(&on, "Hello.\nSCREAMING"), "Hello.");
    assert_eq!(hi(&on, "SCREAMING"), "");
    assert_eq!(hi(&on, "YES!"), "YES!");
    assert_eq!(hi(&on, "I"), "I");
    assert_eq!(hi(&on, "Hello NASA."), "Hello NASA.");
}

#[test]
fn a_cue_that_contains_a_fragment() {
    let on = |fragments: &str| HiRules {
        contains: true,
        contains_fragments: fragments.to_owned(),
        ..off()
    };
    assert_eq!(hi(&on("♪"), "♪ la la la ♪"), "");
    assert_eq!(hi(&on("#"), "Hello.\n# singing"), "");
    assert_eq!(hi(&on("#"), "Hello there."), "Hello there.");
    assert_eq!(hi(&on("♪; # ,♫"), "Hello #there."), "");
    let switched_off = HiRules {
        contains: false,
        ..on("#")
    };
    assert_eq!(hi(&switched_off, "Hello #there."), "Hello #there.");
}

#[test]
fn music_symbols_only() {
    let on = HiRules {
        only_music_symbols: true,
        ..off()
    };
    for input in ["♪", "♫", "♪ ♪", "♫ ♫", "<i>♪</i>", "♪\n♪"] {
        assert_eq!(hi(&on, input), "", "{input:?}");
    }
    assert_eq!(hi(&on, "♪ la la ♪"), "♪ la la ♪");
    assert_eq!(hi(&on, "{sighs}"), "{sighs}");
    assert_eq!(hi(&on, "{\\an8}♪"), "");
    for input in ["♪", "♪ ♪", "<i>♪</i>", "♪\n♪"] {
        assert_eq!(hi(&off(), input), input, "switched off keeps {input:?}");
    }
    let square = HiRules {
        between_square: true,
        ..off()
    };
    assert_ne!(hi(&square, "♪ [singing] ♪"), "");
    let both = HiRules {
        only_music_symbols: true,
        ..square
    };
    assert_eq!(hi(&both, "♪ [singing] ♪"), "");
}

#[test]
fn empty_and_music_only_cues_after_removal() {
    let content = "1\n00:00:01,000 --> 00:00:02,000\n♫ ♫\n\n\
                   2\n00:00:03,000 --> 00:00:04,000\n[sighs]\n\n\
                   3\n00:00:05,000 --> 00:00:06,000\nHello.\n\n";
    let rules = |empty: bool, music: bool| HiRules {
        between_square: true,
        drop_empty_cues: empty,
        drop_music_only_cues: music,
        ..off()
    };
    let texts =
        |out: String| -> Vec<String> { srt::parse(&out).into_iter().map(|c| c.text).collect() };
    assert_eq!(
        texts(remove_from_srt(content, &rules(true, false))),
        ["♫ ♫", "Hello."]
    );
    assert_eq!(
        texts(remove_from_srt(content, &rules(false, false))),
        ["♫ ♫", "", "Hello."]
    );
    assert_eq!(
        texts(remove_from_srt(content, &rules(true, true))),
        ["Hello."]
    );
}

#[test]
fn the_default_rules_are_the_old_apps() {
    let d = HiRules::default();
    assert!(d.between_square && d.between_round && d.between_curly && !d.between_question);
    assert!(d.before_colon && d.colon_only_uppercase && !d.colon_only_separate_line);
    assert!(!d.uppercase_lines && !d.contains && d.only_music_symbols);
    assert!(d.drop_empty_cues && d.drop_music_only_cues);
    assert_eq!(
        (d.custom_open.as_str(), d.custom_close.as_str()),
        ("♪", "♪")
    );
}

#[test]
fn the_chip_counts_the_nine_main_rules_only() {
    let count = |rules: &HiRules| {
        let c = rules.rule_count();
        (c.active, c.total)
    };
    assert_eq!(count(&off()), (0, 9));
    // The defaults: brackets, parentheses, curly brackets, before a colon, music symbols.
    assert_eq!(count(&HiRules::default()), (5, 9));
    // Modifiers and what happens after removal are not rules of their own.
    let modifiers = HiRules {
        only_separate_line: true,
        colon_only_uppercase: true,
        colon_only_separate_line: true,
        drop_empty_cues: true,
        drop_music_only_cues: true,
        ..off()
    };
    assert_eq!(count(&modifiers), (0, 9));
    let all = HiRules {
        between_square: true,
        between_round: true,
        between_curly: true,
        between_question: true,
        custom_pair: true,
        before_colon: true,
        uppercase_lines: true,
        contains: true,
        only_music_symbols: true,
        ..off()
    };
    assert_eq!(count(&all), (9, 9));
}
