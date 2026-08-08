use crate::{
    brackets::BracketHighlight,
    build_system::BuildSystem,
    completion::AutoCompleter,
    filetype::Filetype,
    find_replace::FindReplace,
    folding::FoldState,
    macros::{MacroActionKind, MacroManager},
    project::GeanyProject,
    symbols::SymbolParser,
};

#[test]
fn filetype_detection() {
    assert_eq!(Filetype::from_ext("rs"), Filetype::Rust);
    assert_eq!(Filetype::from_ext("CPP"), Filetype::Cpp);
    assert_eq!(Filetype::from_ext("tsx"), Filetype::TypeScript);
    assert_eq!(Filetype::from_ext("unknown"), Filetype::PlainText);
}

#[test]
fn fold_parse_balanced_braces() {
    let src = "fn a() {\n    let x = {\n        1\n    };\n}\n";
    let mut f = FoldState::new();
    f.parse(src);
    assert_eq!(f.regions.len(), 2);
    assert!(f.regions.iter().any(|r| r.start == 0));
    assert!(f.regions.iter().any(|r| r.start == 1));
    for r in &f.regions {
        assert!(r.end >= r.start, "region end before start: {r:?}");
    }
}

#[test]
fn fold_parse_does_not_underflow_on_more_closes_than_opens() {
    let src = "fn a() {\n    if c { x } }\n}\n}\n";
    let mut f = FoldState::new();
    f.parse(src);
    for r in &f.regions {
        assert!(r.end >= r.start);
    }
}

#[test]
fn fold_toggle_and_visibility() {
    let src = "fn a() {\n    b\n    c\n}\n";
    let mut f = FoldState::new();
    f.parse(src);
    let start = f.regions[0].start;
    f.toggle(start);
    let vlines = f.get_visual_lines(4);
    assert!(vlines[start].visible);
    assert!(vlines[start].is_fold_start);
    assert!(!vlines[start + 1].visible);
}

#[test]
fn bracket_matching_finds_pair() {
    let s = "fn a() { b }";
    let b = BracketHighlight::find(s, 7).expect("should find match");
    assert_eq!(s.chars().nth(b.open_pos.unwrap()), Some('{'));
    assert_eq!(s.chars().nth(b.close_pos.unwrap()), Some('}'));
}

#[test]
fn completion_matches_prefix() {
    let mut ac = AutoCompleter::new();
    ac.trigger("let x = fn", Filetype::Rust, &[]);
    assert!(ac.items.iter().any(|i| i.label == "fn"));
    assert!(ac.show);
}

#[test]
fn completion_navigation_wraps() {
    let mut ac = AutoCompleter::new();
    ac.trigger("fn", Filetype::Rust, &[]);
    assert!(!ac.items.is_empty());
    ac.selected = 0;
    ac.prev();
    assert_eq!(ac.selected, ac.items.len() - 1);
    ac.next();
    assert_eq!(ac.selected, 0);
}

#[test]
fn symbol_parser_finds_rust_items() {
    let src = "struct Foo;\nfn bar() {}\nenum Baz { A }\n";
    let syms = SymbolParser::parse(src, Filetype::Rust);
    let names: Vec<&str> = syms.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"Foo"));
    assert!(names.contains(&"bar"));
    assert!(names.contains(&"Baz"));
}

#[test]
fn find_replace_regex_and_case() {
    let mut fr = FindReplace::new();
    fr.search = "foo".to_string();
    fr.case_sens = false;
    let hits = fr.search("Foo foo FOO\nnothing here\nfoo again");
    assert_eq!(hits, vec![0, 2]);
    fr.replace = "bar".to_string();
    assert_eq!(fr.replace("Foo foo"), "bar bar");
}

#[test]
fn whole_word_find() {
    let mut fr = FindReplace::new();
    fr.search = "is".to_string();
    fr.whole_word = true;
    let hits = fr.search("this is island");
    assert_eq!(hits.len(), 1);
}

#[test]
fn macro_record_and_replay() {
    let mut mm = MacroManager::new();
    mm.start();
    mm.record(MacroActionKind::Insert, Some("hi".to_string()));
    mm.record(MacroActionKind::NewLine, None);
    mm.stop();
    let out = mm.execute("base ");
    assert_eq!(out, "base hi\n");
}

#[test]
fn project_roundtrip() {
    let p = GeanyProject::default();
    let tmp = std::env::temp_dir().join("geany_rs_test.geany");
    p.save(tmp.to_str().unwrap()).unwrap();
    let loaded = GeanyProject::load(tmp.to_str().unwrap()).unwrap();
    assert_eq!(loaded.name, p.name);
    let _ = std::fs::remove_file(tmp);
}

#[test]
fn build_expand_substitutes_file_and_name() {
    let cmd = "gcc \"{file}\" -o \"{name}\"";
    let expanded = BuildSystem::expand(cmd, &Some("/tmp/main.c".to_string()));
    assert_eq!(expanded, "gcc \"/tmp/main.c\" -o \"main\"");
}
