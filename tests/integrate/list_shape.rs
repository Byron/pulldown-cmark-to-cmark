use pulldown_cmark::{utils::TextMergeStream, Event, Options, Parser, Tag};
use pulldown_cmark_to_cmark::{cmark, State};

fn wrap(tag: Tag<'static>, body: Vec<Event<'static>>) -> Vec<Event<'static>> {
    let end = tag.to_end();
    let mut events = vec![Event::Start(tag)];
    events.extend(body);
    events.push(Event::End(end));
    events
}

fn check_layout(events: &[Event<'_>], expected: &str) {
    let mut output = String::new();
    cmark(events, &mut output, Options::all()).unwrap();
    assert_eq!(output, expected);
    let mut state = State::new(Options::all(), Default::default());
    let mut incremental = String::new();
    for event in events {
        state.process([event], &mut incremental).unwrap();
    }
    state.finish(&mut incremental).unwrap();
    assert_eq!(incremental, expected);
}

#[test]
fn compact_nested_lists_keep_their_events() {
    for depth in [16, 256, 2048] {
        let input = format!("{}x\n", "- ".repeat(depth));
        let mut output = String::new();
        cmark(Parser::new(&input), &mut output, Options::empty()).unwrap();
        assert_eq!(output.len(), 2 * depth + 1);
        assert!(TextMergeStream::new(Parser::new(&input)).eq(TextMergeStream::new(Parser::new(&output))));
    }
}

#[test]
fn edited_list_children_keep_their_layout() {
    // Balanced edited streams need not have an Item immediately under every List.
    let body = vec![Event::Text("x".into()), Event::Rule];
    for (child, expected) in [
        (None, "x\n***"),
        (Some(Tag::Item), "* x\n  ***"),
        (Some(Tag::Paragraph), "x\n***"),
        (Some(Tag::BlockQuote(None)), "\n > \n > x\n > ***"),
        (Some(Tag::List(None)), "\nx\n***"),
    ] {
        let body = child.map_or_else(|| body.clone(), |tag| wrap(tag, body.clone()));
        check_layout(&wrap(Tag::List(None), body), expected);
    }
}

#[test]
fn many_list_children_do_not_wrap_layout_counts() {
    for count in [1, 2, 255, 256, 257, 300] {
        let paragraph = || wrap(Tag::Paragraph, vec![Event::Text("x".into())]);
        let mut paragraphs = Vec::new();
        for _ in 0..count {
            paragraphs.extend(paragraph());
        }
        let expected = if count == 1 {
            "* [cmark-loose-1]: <>\n  \n  x".to_owned()
        } else {
            format!("* x{}", "\n  \n  x".repeat(count - 1))
        };
        check_layout(&wrap(Tag::List(None), wrap(Tag::Item, paragraphs.clone())), &expected);

        let mut mixed = vec![Event::Text("lead".into())];
        mixed.extend(paragraphs);
        check_layout(
            &wrap(Tag::List(None), wrap(Tag::Item, mixed)),
            &format!("* lead\n  x{}", "\n  \n  x".repeat(count - 1)),
        );

        let mut items = Vec::new();
        for _ in 0..count {
            items.extend(wrap(Tag::Item, paragraph()));
        }
        let expected = if count == 1 {
            expected
        } else {
            format!("* x{}", "\n\n* x".repeat(count - 1))
        };
        check_layout(&wrap(Tag::List(None), items), &expected);
    }
}
