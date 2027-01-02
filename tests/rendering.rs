mod support;
use core_diag::{builder::*, recipe, Recipe};
use serde_json::{json, Value};

fn o() -> Origin {
    Origin::Synthetic("render fixture".into())
}
fn e(node: ExprNode<Expr, Block>) -> Expr {
    Expr::new(o(), node)
}
fn b() -> BlockBuilder {
    BlockBuilder::new(o())
}
fn text(value: &str) -> Expr {
    e(ExprNode::Literal(Literal::String(value.into())))
}
fn num(value: u64) -> Expr {
    e(ExprNode::Literal(Literal::Unsigned {
        value: value.into(),
        width: IntegerWidth::W64,
    }))
}
fn bytes(value: &[u8]) -> Expr {
    e(ExprNode::RetainedBytes(
        value
            .iter()
            .map(|v| {
                e(ExprNode::Literal(Literal::Unsigned {
                    value: (*v).into(),
                    width: IntegerWidth::W8,
                }))
            })
            .collect(),
    ))
}
fn call(function: &Symbol, args: Vec<Expr>) -> Expr {
    e(ExprNode::Call {
        function: function.id.clone(),
        type_arguments: vec![],
        receiver: None,
        arguments: args.into_iter().map(Argument::Value).collect(),
    })
}
fn record(r: &Recipe, name: &str, args: Vec<Expr>) -> Expr {
    call(&r.records[name].constructor, args)
}
fn seq(r: &Recipe, name: &str, values: Vec<Expr>) -> Expr {
    e(ExprNode::Sequence {
        item: r.records[name].ty(),
        values,
    })
}
fn message(r: &Recipe, value: &str) -> Expr {
    record(
        r,
        "Message",
        vec![
            text(value),
            e(ExprNode::None(Type::String)),
            seq(r, "MessageArg", vec![]),
        ],
    )
}
fn message_json(value: &str) -> Value {
    json!({"fallback":value,"key":null,"arguments":[]})
}
fn diagnostic(
    r: &Recipe,
    primary: Expr,
    labels: Vec<Expr>,
    notes: Vec<Expr>,
    fixes: Vec<Expr>,
    message: Expr,
) -> Expr {
    record(
        r,
        "Diagnostic",
        vec![
            text("error"),
            e(ExprNode::Some(text("E42"))),
            message,
            primary,
            seq(r, "Label", labels),
            seq(r, "Message", notes),
            seq(r, "SuggestedFix", fixes),
        ],
    )
}
fn set(r: &Recipe, ds: Vec<Expr>) -> Expr {
    record(r, "DiagnosticSet", vec![seq(r, "Diagnostic", ds)])
}
fn empty_sources(r: &Recipe) -> Expr {
    seq(r, "SourceSnapshot", vec![])
}
fn snapshot(r: &Recipe, source: &str, input: &[u8]) -> Expr {
    record(r, "SourceSnapshot", vec![text(source), bytes(input)])
}

struct Cases {
    r: Recipe,
    symbols: Symbols,
    draft: DraftProgram,
    functions: Vec<Symbol>,
    expected: String,
}
impl Cases {
    fn new() -> Self {
        let module = ModuleKey::new("core-diag.render-tests", "1");
        Self {
            r: recipe(),
            symbols: Symbols::new(module.clone()),
            draft: ProgramBuilder::new(module).finish(),
            functions: vec![],
            expected: String::new(),
        }
    }
    fn sym(&mut self, label: &str) -> Symbol {
        self.symbols.allocate(label, o())
    }
    fn check(
        &mut self,
        label: &str,
        renderer: &str,
        data: Expr,
        sources: Expr,
        expected: Result<&str, &str>,
    ) {
        let f = self.sym(label);
        let value = self.sym("value");
        let failure = self.sym("failure");
        let (yes, no) = match expected {
            Ok(wanted) => (eq(value.read(), text(wanted)), boolean(false)),
            Err(wanted) => (boolean(false), eq(failure.read(), text(wanted))),
        };
        let test = e(ExprNode::Match {
            value: call(&self.r.functions[renderer], vec![data, sources]),
            arms: vec![
                Arm {
                    pattern: Pattern::Ok,
                    binding: Some(value),
                    body: b().yield_(yes),
                },
                Arm {
                    pattern: Pattern::Err,
                    binding: Some(failure),
                    body: b().yield_(no),
                },
            ],
        });
        let message = e(ExprNode::If {
            condition: test,
            then_block: b().yield_(text(label)),
            else_block: b().yield_(text(&format!("FAIL: {label}"))),
        });
        let body = b()
            .eval(call(&self.r.functions["write_console"], vec![message]))
            .finish();
        self.draft.functions.push(
            FunctionBuilder::new(
                f.clone(),
                Signature {
                    receiver: None,
                    parameters: vec![],
                    result: Type::Unit,
                    effects: Effects {
                        may_trap: true,
                        ..Effects::default()
                    },
                },
                Implementation::Body(body),
            )
            .finish(),
        );
        self.functions.push(f);
        self.expected += label;
        self.expected.push('\n');
    }
    // Locations are built at runtime through Provenance, never host-calculated
    // runtime objects. Unexpected constructor errors are visible test failures.
    fn location(&mut self, source: &str, input: &[u8], start: u64, end: u64, binary: bool) -> Expr {
        let value = self.sym("location");
        let function = self.sym("fixture_location");
        let constructor = if binary {
            &self.r.provenance.binary_location
        } else {
            &self.r.provenance.text_location
        };
        let expression = e(ExprNode::Match {
            value: call(
                constructor,
                vec![text(source), bytes(input), num(start), num(end)],
            ),
            arms: vec![
                Arm {
                    pattern: Pattern::Ok,
                    binding: Some(value.clone()),
                    body: b().yield_(value.read()),
                },
                Arm {
                    pattern: Pattern::Err,
                    binding: None,
                    body: b().yield_(e(ExprNode::Record {
                        ty: self.r.provenance.location_type(),
                        fields: vec![
                            (
                                self.r.provenance.location_source.id.clone(),
                                text("INVALID CONSTRUCTOR"),
                            ),
                            (self.r.provenance.location_start.id.clone(), num(0)),
                            (self.r.provenance.location_end.id.clone(), num(0)),
                            (
                                self.r.provenance.location_text.id.clone(),
                                e(ExprNode::None(self.r.provenance.text_range_type())),
                            ),
                            (self.r.provenance.location_bytes.id.clone(), bytes(&[])),
                        ],
                    })),
                },
            ],
        });
        self.draft.functions.push(
            FunctionBuilder::new(
                function.clone(),
                Signature {
                    receiver: None,
                    parameters: vec![],
                    result: self.r.provenance.location_type(),
                    effects: Effects {
                        may_trap: true,
                        ..Effects::default()
                    },
                },
                Implementation::Body(b().yield_(expression)),
            )
            .finish(),
        );
        call(&function, vec![])
    }
    fn finish(self) {
        let linked = Linker::new(self.draft)
            .import(self.r.provenance.draft)
            .import(self.r.draft)
            .import_library(self.r.byte_text)
            .link()
            .unwrap();
        let ids: Vec<_> = self
            .functions
            .iter()
            .map(|s| FunctionInstance::monomorphic(linked.remap(&s.id).unwrap().clone()))
            .collect();
        let checked = linked.check().unwrap();
        support::verify(&checked, &ids, &self.expected);
    }
}
fn eq(a: Expr, z: Expr) -> Expr {
    e(ExprNode::Primitive {
        operation: Primitive::Equal,
        operands: vec![a, z],
    })
}
fn boolean(value: bool) -> Expr {
    e(ExprNode::Literal(Literal::Bool(value)))
}

#[test]
fn renderers_and_console_execute_on_all_four_targets() {
    let mut c = Cases::new();
    c.check(
        "empty human",
        "render_human",
        set(&c.r, vec![]),
        empty_sources(&c.r),
        Ok(""),
    );
    c.check(
        "empty JSON",
        "render_json",
        set(&c.r, vec![]),
        empty_sources(&c.r),
        Ok("{\"diagnostics\":[]}"),
    );
    // Unicode, CRLF, first source line, secondary origins, notes and edits.
    let source = "example.src@1";
    let input = "α\r\nlet 🙂 = ?;\r\nlast";
    let loc = c.location(source, input.as_bytes(), 15, 16, false);
    let label_loc = c.location("other@1", b"other", 0, 5, false);
    let msg = "bad \"token\" \\ {} π";
    let label = record(
        &c.r,
        "Label",
        vec![label_loc, e(ExprNode::Some(message(&c.r, "related")))],
    );
    let edit = record(&c.r, "TextEdit", vec![loc.clone(), text("42")]);
    let fix = record(
        &c.r,
        "SuggestedFix",
        vec![
            message(&c.r, "replace it"),
            seq(&c.r, "TextEdit", vec![edit]),
        ],
    );
    let msg_expr = record(
        &c.r,
        "Message",
        vec![
            text(msg),
            e(ExprNode::Some(text("parse.bad"))),
            seq(
                &c.r,
                "MessageArg",
                vec![
                    record(&c.r, "MessageArg", vec![text("x"), text("a")]),
                    record(&c.r, "MessageArg", vec![text("x"), text("b")]),
                ],
            ),
        ],
    );
    let d = diagnostic(
        &c.r,
        e(ExprNode::Some(loc)),
        vec![label],
        vec![message(&c.r, "try again")],
        vec![fix],
        msg_expr,
    );
    let data = set(&c.r, vec![d.clone()]);
    let sources = seq(
        &c.r,
        "SourceSnapshot",
        vec![
            snapshot(&c.r, source, input.as_bytes()),
            snapshot(&c.r, "other@1", b"other"),
        ],
    );
    let human = format!("error[E42]: {msg}\n  --> {source}:2:9\n  | let 🙂 = ?;\n  --> other@1:1:1\n  | other\n  = related\n  = note: try again\n  = help: replace it\n  --> {source}:2:9\n  | let 🙂 = ?;\n  = replacement: \"42\"");
    c.check(
        "human complete",
        "render_human",
        data.clone(),
        sources.clone(),
        Ok(&human),
    );
    let location_json = json!({"source":source,"start":15,"end":16,"text":{"start":{"offset":15,"line":2,"column":9},"end":{"offset":16,"line":2,"column":10}},"source_line":"let 🙂 = ?;"});
    let other_json = json!({"source":"other@1","start":0,"end":5,"text":{"start":{"offset":0,"line":1,"column":1},"end":{"offset":5,"line":1,"column":6}},"source_line":"other"});
    let full_json = format!(
        "{{\"diagnostics\":[{}]}}",
        ordered_diagnostic_json(msg, location_json, other_json)
    );
    // Generate the exact public schema order with an independent host oracle.
    c.check(
        "JSON complete",
        "render_json",
        data,
        sources,
        Ok(&full_json),
    );
    let no_primary = diagnostic(
        &c.r,
        e(ExprNode::None(c.r.provenance.location_type())),
        vec![],
        vec![],
        vec![],
        message(&c.r, "global"),
    );
    c.check(
        "global and duplicates",
        "render_human",
        set(&c.r, vec![no_primary.clone(), no_primary]),
        empty_sources(&c.r),
        Ok("error[E42]: global\nerror[E42]: global"),
    );
    for (name, input, start, end, expected) in [
        (
            "LF Unicode",
            "é🙂\nx",
            2,
            6,
            "error[E42]: test\n  --> src@1:1:2\n  | é🙂",
        ),
        (
            "EOF empty line",
            "a\n",
            2,
            2,
            "error[E42]: test\n  --> src@1:2:1\n  | ",
        ),
        (
            "empty source",
            "",
            0,
            0,
            "error[E42]: test\n  --> src@1:1:1\n  | ",
        ),
        (
            "multiline range",
            "abc\ndef",
            1,
            6,
            "error[E42]: test\n  --> src@1:1:2\n  | abc",
        ),
        (
            "standalone CR",
            "a\rb",
            1,
            2,
            "error[E42]: test\n  --> src@1:1:2\n  | a\rb",
        ),
    ] {
        let loc = c.location("src@1", input.as_bytes(), start, end, false);
        let d = diagnostic(
            &c.r,
            e(ExprNode::Some(loc)),
            vec![],
            vec![],
            vec![],
            message(&c.r, "test"),
        );
        c.check(
            name,
            "render_human",
            set(&c.r, vec![d]),
            seq(
                &c.r,
                "SourceSnapshot",
                vec![snapshot(&c.r, "src@1", input.as_bytes())],
            ),
            Ok(expected),
        );
    }
    let loc = c.location("lost@1", b"abc", 1, 2, false);
    let d = diagnostic(
        &c.r,
        e(ExprNode::Some(loc)),
        vec![],
        vec![],
        vec![],
        message(&c.r, "test"),
    );
    c.check(
        "missing snapshot",
        "render_human",
        set(&c.r, vec![d.clone()]),
        empty_sources(&c.r),
        Ok("error[E42]: test\n  --> lost@1:1:2"),
    );
    c.check(
        "wrong revision",
        "render_human",
        set(&c.r, vec![d.clone()]),
        seq(
            &c.r,
            "SourceSnapshot",
            vec![snapshot(&c.r, "lost@2", b"xyz")],
        ),
        Ok("error[E42]: test\n  --> lost@1:1:2"),
    );
    for (name, bytes, code) in [
        ("snapshot mismatch", &b"xyz"[..], "source-snapshot-mismatch"),
        ("invalid UTF8 snapshot", &b"\xffbc"[..], "invalid-utf8"),
        ("short snapshot", &b"a"[..], "invalid-range"),
    ] {
        c.check(
            name,
            "render_human",
            set(&c.r, vec![d.clone()]),
            seq(
                &c.r,
                "SourceSnapshot",
                vec![snapshot(&c.r, "lost@1", bytes)],
            ),
            Err(code),
        );
    }
    let binary = c.location("packet@1", &[0xff, 0, 7], 0, 2, true);
    let d = diagnostic(
        &c.r,
        e(ExprNode::Some(binary)),
        vec![],
        vec![],
        vec![],
        message(&c.r, "binary"),
    );
    c.check(
        "binary range",
        "render_human",
        set(&c.r, vec![d]),
        seq(
            &c.r,
            "SourceSnapshot",
            vec![snapshot(&c.r, "packet@1", &[0xff, 0, 7])],
        ),
        Ok("error[E42]: binary\n  --> packet@1:bytes 0..2"),
    );
    // All ASCII controls, quotes, backslashes, astral characters, literal braces,
    // separators and maximum-width numbers must survive JSON serialization.
    let controls: String = (0..32).map(char::from).collect();
    let special = format!("{controls}\"\\{{}}é🙂\u{2028}\u{2029}");
    let d = diagnostic(
        &c.r,
        e(ExprNode::None(c.r.provenance.location_type())),
        vec![],
        vec![],
        vec![],
        message(&c.r, &special),
    );
    let quoted = json_quote(&special);
    let wanted = format!("{{\"diagnostics\":[{{\"severity\":\"error\",\"code\":\"E42\",\"message\":{{\"fallback\":{quoted},\"key\":null,\"arguments\":[]}},\"primary\":null,\"labels\":[],\"notes\":[],\"fixes\":[]}}]}}");
    c.check(
        "JSON controls",
        "render_json",
        set(&c.r, vec![d]),
        empty_sources(&c.r),
        Ok(&wanted),
    );
    let d = record(
        &c.r,
        "Diagnostic",
        vec![
            text("warning"),
            e(ExprNode::None(Type::String)),
            message(&c.r, "careful"),
            e(ExprNode::None(c.r.provenance.location_type())),
            seq(&c.r, "Label", vec![]),
            seq(
                &c.r,
                "Message",
                vec![message(&c.r, "same"), message(&c.r, "same")],
            ),
            seq(&c.r, "SuggestedFix", vec![]),
        ],
    );
    c.check(
        "optional code and repeated notes",
        "render_human",
        set(&c.r, vec![d]),
        empty_sources(&c.r),
        Ok("warning: careful\n  = note: same\n  = note: same"),
    );
    let l = &c.r.provenance;
    let raw = e(ExprNode::Record {
        ty: l.location_type(),
        fields: vec![
            (l.location_source.id.clone(), text("external@1")),
            (l.location_start.id.clone(), num(u64::MAX)),
            (l.location_end.id.clone(), num(u64::MAX)),
            (
                l.location_text.id.clone(),
                e(ExprNode::None(l.text_range_type())),
            ),
            (l.location_bytes.id.clone(), bytes(&[])),
        ],
    });
    let d = diagnostic(
        &c.r,
        e(ExprNode::Some(raw)),
        vec![],
        vec![],
        vec![],
        message(&c.r, "max"),
    );
    c.check(
        "maximum UInt64",
        "render_human",
        set(&c.r, vec![d.clone()]),
        empty_sources(&c.r),
        Ok("error[E42]: max\n  --> external@1:bytes 18446744073709551615..18446744073709551615"),
    );
    c.check("binary JSON and missing text", "render_json", set(&c.r, vec![d]), empty_sources(&c.r), Ok("{\"diagnostics\":[{\"severity\":\"error\",\"code\":\"E42\",\"message\":{\"fallback\":\"max\",\"key\":null,\"arguments\":[]},\"primary\":{\"source\":\"external@1\",\"start\":18446744073709551615,\"end\":18446744073709551615,\"text\":null,\"source_line\":null},\"labels\":[],\"notes\":[],\"fixes\":[]}]}") );
    c.finish();
}
// Explicit schema order, independently serialized leaf strings and numbers.
fn json_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn loc_json(v: &Value) -> String {
    let position = |p: &Value| {
        format!(
            "{{\"offset\":{},\"line\":{},\"column\":{}}}",
            p["offset"], p["line"], p["column"]
        )
    };
    format!("{{\"source\":{},\"start\":{},\"end\":{},\"text\":{{\"start\":{},\"end\":{}}},\"source_line\":{}}}", v["source"], v["start"], v["end"], position(&v["text"]["start"]), position(&v["text"]["end"]), v["source_line"])
}
fn ordered_diagnostic_json(msg: &str, location: Value, other: Value) -> String {
    let loc = loc_json(&location);
    let other = loc_json(&other);
    let message = |s: &str| {
        let v = message_json(s);
        format!(
            "{{\"fallback\":{},\"key\":null,\"arguments\":[]}}",
            v["fallback"]
        )
    };
    format!("{{\"severity\":\"error\",\"code\":\"E42\",\"message\":{{\"fallback\":{},\"key\":\"parse.bad\",\"arguments\":[{{\"name\":\"x\",\"value\":\"a\"}},{{\"name\":\"x\",\"value\":\"b\"}}]}},\"primary\":{loc},\"labels\":[{{\"location\":{other},\"message\":{}}}],\"notes\":[{}],\"fixes\":[{{\"message\":{},\"edits\":[{{\"location\":{loc},\"replacement\":\"42\"}}]}}]}}", json_quote(msg), message("related"), message("try again"), message("replace it"))
}
