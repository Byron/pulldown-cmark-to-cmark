use pulldown_cmark::{utils::TextMergeStream, Event, Options as ParserOptions, Parser};
use pulldown_cmark_to_cmark::{cmark, cmark_with_source_range, State};

fn events(source: &str, options: ParserOptions) -> Vec<Event<'_>> {
    TextMergeStream::new(Parser::new_ext(source, options)).collect()
}

fn check_roundtrip(source: &str, options: ParserOptions) -> String {
    let parsed: Vec<_> = Parser::new_ext(source, options).collect();
    let mut output = String::new();
    cmark(parsed.iter(), &mut output, options).unwrap();
    assert_eq!(
        events(source, options),
        events(&output, options),
        "{source:?} -> {output:?}"
    );
    output
}

#[test]
fn immediately_nested_plain_quotes_use_linear_output() {
    for depth in [16, 64, 128, 256, 512, 1024, 2048] {
        let source = format!("{}x\n", ">".repeat(depth));
        let output = check_roundtrip(&source, ParserOptions::empty());
        assert!(output.len() <= 8 * depth + 16, "depth={depth}, output={}", output.len());
    }
}

#[test]
fn compact_quotes_preserve_container_boundaries_and_alerts() {
    for kind in ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"] {
        check_roundtrip(&format!("> [!{kind}]\n> text\n"), ParserOptions::all());
        check_roundtrip(&format!(">>> [!{kind}]\n>>> text\n"), ParserOptions::all());
    }
    for source in [
        ">>> x\n",
        ">>>\n",
        ">>> x\n> y\n",
        "> a\n>\n>>> b\n>\n> c\n",
        "* >>> x\n",
        "* >>> x\n\n  after\n",
        "* outer\n  * >>> x\n\n    after\n",
        "> > [!NOTE]\n> > note\n",
        "> [!TIP]\n>>> text\n",
        ">>> [!WARNING]\n>>> text\n",
        "> > ~~~\n> > code\n> > ~~~\n",
        ">>> # heading\n",
        ">>> <div>\n>>> html\n>>> </div>\n",
        "> > * one\n> > * two\n",
        ">>> term\n>>> : definition\n",
    ] {
        check_roundtrip(source, ParserOptions::all());
    }
}

#[test]
fn nested_quotes_keep_incremental_and_source_range_output() {
    let source = format!("{}é **x**\n", ">".repeat(32));
    let options = ParserOptions::empty();
    let parsed: Vec<_> = Parser::new_ext(&source, options).collect();
    let expected = check_roundtrip(&source, options);
    let mut state = State::new(options, Default::default());
    let mut incremental = String::new();
    for event in &parsed {
        state.process([event], &mut incremental).unwrap();
    }
    state.finish(&mut incremental).unwrap();
    assert_eq!(incremental, expected);
    let mut ranged = String::new();
    cmark_with_source_range(
        Parser::new_ext(&source, options)
            .into_offset_iter()
            .map(|(event, range)| (event, Some(range))),
        &source,
        &mut ranged,
        options,
    )
    .unwrap();
    assert_eq!(events(&source, options), events(&ranged, options));
    assert!(ranged.len() < 512);
}
