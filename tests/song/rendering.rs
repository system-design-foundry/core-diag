use song_output::*;

fn bytes(input: &[u8]) -> RetainedBytes {
    RetainedBytes::from_vec(input.to_vec())
}

fn message(text: &str) -> Message {
    make_Message(text.into(), None, vec![])
}

fn report(primary: Location, text: &str) -> DiagnosticSet {
    make_DiagnosticSet(vec![make_Diagnostic(
        "error".into(),
        None,
        message(text),
        Some(primary),
        vec![],
        vec![],
        vec![],
    )])
}

#[test]
fn renderers_preserve_the_complete_diagnostic_and_source_line() {
    let source = String::from("example.src@1");
    let other = String::from("other@1");
    let input = bytes("α\r\nlet 🙂 = ?;\r\nlast".as_bytes());
    let related_input = bytes(b"other");
    let primary = text_location(source.clone(), input.clone(), 15, 16).unwrap();
    let related = text_location(other.clone(), related_input.clone(), 0, 5).unwrap();
    let text = "bad \"token\" \\ {} π";
    let summary = make_Message(
        text.into(),
        Some("parse.bad".into()),
        vec![
            make_MessageArg("x".into(), "a".into()),
            make_MessageArg("x".into(), "b".into()),
        ],
    );
    let diagnostic = make_Diagnostic(
        "error".into(),
        Some("E42".into()),
        summary,
        Some(primary.clone()),
        vec![make_Label(related, Some(message("related")))],
        vec![message("try again"), message("try again")],
        vec![make_SuggestedFix(
            message("replace it"),
            vec![make_TextEdit(primary, "42".into())],
        )],
    );
    let sources = vec![
        make_SourceSnapshot(source, input),
        make_SourceSnapshot(other, related_input),
    ];
    let report = make_DiagnosticSet(vec![diagnostic]);

    assert_eq!(
        render_human(report.clone(), sources.clone()).unwrap(),
        concat!(
            "error[E42]: bad \"token\" \\ {} π",
            "\n  --> example.src@1:2:9\n  | let 🙂 = ?;",
            "\n  --> other@1:1:1\n  | other\n  = related",
            "\n  = note: try again\n  = note: try again",
            "\n  = help: replace it\n  --> example.src@1:2:9\n  | let 🙂 = ?;",
            "\n  = replacement: \"42\"",
        )
    );

    let primary = r#"{"source":"example.src@1","start":15,"end":16,"text":{"start":{"offset":15,"line":2,"column":9},"end":{"offset":16,"line":2,"column":10}},"source_line":"let 🙂 = ?;"}"#;
    let related = r#"{"source":"other@1","start":0,"end":5,"text":{"start":{"offset":0,"line":1,"column":1},"end":{"offset":5,"line":1,"column":6}},"source_line":"other"}"#;
    let expected = [
        r#"{"diagnostics":[{"severity":"error","code":"E42","message":{"fallback":"bad \"token\" \\ {} π","key":"parse.bad","arguments":[{"name":"x","value":"a"},{"name":"x","value":"b"}]},"primary":"#,
        primary,
        r#","labels":[{"location":"#,
        related,
        r#","message":{"fallback":"related","key":null,"arguments":[]}}],"notes":[{"fallback":"try again","key":null,"arguments":[]},{"fallback":"try again","key":null,"arguments":[]}],"fixes":[{"message":{"fallback":"replace it","key":null,"arguments":[]},"edits":[{"location":"#,
        primary,
        r#","replacement":"42"}]}]}]}"#,
    ]
    .concat();
    assert_eq!(render_json(report, sources).unwrap(), expected);
}

#[test]
fn source_errors_and_first_line_boundaries_follow_provenance() {
    let source = String::from("src@1");
    for (input, start, end, expected) in [
        ("é🙂\nx", 2, 6, "1:2\n  | é🙂"),
        ("a\n", 2, 2, "2:1\n  | "),
        ("", 0, 0, "1:1\n  | "),
        ("abc\ndef", 1, 6, "1:2\n  | abc"),
        ("a\rb", 1, 2, "1:2\n  | a\rb"),
    ] {
        let input = bytes(input.as_bytes());
        let primary = text_location(source.clone(), input.clone(), start, end).unwrap();
        assert_eq!(
            render_human(
                report(primary, "test"),
                vec![make_SourceSnapshot(source.clone(), input)],
            )
            .unwrap(),
            format!("error: test\n  --> src@1:{expected}"),
        );
    }

    let primary = text_location(source.clone(), bytes(b"abc"), 1, 2).unwrap();
    let report = report(primary, "test");
    let unrelated = vec![make_SourceSnapshot("src@2".into(), bytes(b"xyz"))];
    assert_eq!(
        render_human(report.clone(), unrelated.clone()).unwrap(),
        "error: test\n  --> src@1:1:2"
    );
    assert!(
        render_json(report.clone(), unrelated)
            .unwrap()
            .contains(r#""source_line":null"#)
    );
    for (input, error) in [
        (&b"xyz"[..], "source-snapshot-mismatch"),
        (&b"\xffbc"[..], "invalid-utf8"),
        (&b"a"[..], "invalid-range"),
        ("éx".as_bytes(), "utf8-boundary"),
    ] {
        let snapshots = vec![make_SourceSnapshot(source.clone(), bytes(input))];
        for render in [render_human, render_json] {
            assert_eq!(
                render(report.clone(), snapshots.clone()).unwrap_err(),
                error
            );
        }
    }
}

#[test]
fn json_escapes_controls_and_emits_exact_unsigned_offsets() {
    let empty = make_DiagnosticSet(vec![]);
    assert_eq!(render_human(empty.clone(), vec![]).unwrap(), "");
    assert_eq!(render_json(empty, vec![]).unwrap(), r#"{"diagnostics":[]}"#);

    let max = u64::MAX;
    let primary = unchecked_binary(&"binary@1".into(), &max);
    let controls: String = (0u8..32).map(char::from).collect();
    let text = format!("{controls}\"\\{{}}é🙂\u{2028}\u{2029}");
    let report = report(primary, &text);
    let snapshots = vec![make_SourceSnapshot("binary@1".into(), bytes(&[0xff]))];
    let escaped: String = (0..32).map(|control| format!("\\u{control:04x}")).collect();
    let expected_json = [
        r#"{"diagnostics":[{"severity":"error","code":null,"message":{"fallback":""#,
        &escaped,
        "\\\"\\\\{}é🙂\u{2028}\u{2029}",
        r#"","key":null,"arguments":[]},"primary":{"source":"binary@1","start":18446744073709551615,"end":18446744073709551615,"text":null,"source_line":null},"labels":[],"notes":[],"fixes":[]}]}"#,
    ]
    .concat();
    assert_eq!(
        render_json(report.clone(), snapshots.clone()).unwrap(),
        expected_json
    );
    assert_eq!(
        render_human(report, snapshots).unwrap(),
        format!("error: {text}\n  --> binary@1:bytes {max}..{max}"),
    );
}

#[test]
fn console_adapter_writes_only_stdout() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_console"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, "diagnostic Ω\n".as_bytes());
    assert!(output.stderr.is_empty());
}

#[test]
fn registered_utf8_uses_byte_lengths_and_exact_failure_payloads() {
    let text = String::from("α🙂");
    assert_eq!(codec_round_trip(&text, &6), Ok(text.clone()));
    assert_eq!(codec_round_trip(&text, &5), Err(6));
    assert_eq!(codec_round_trip(&String::new(), &0), Ok(String::new()));

    let malformed = bytes(b"ok\xff");
    assert_eq!(codec_decode(&malformed, &3), Err(vec![2]));
    assert_eq!(codec_decode(&malformed, &2), Err(vec![3, 2]));
}
