//! Renderer algorithms are ordinary Builder nodes, including JSON escaping,
//! decimal formatting, source lookup, and console emission.
use super::*;

fn e(node: ExprNode<Expr, Block>) -> Expr {
    Expr::new(origin("renderer"), node)
}
fn b() -> BlockBuilder {
    BlockBuilder::new(origin("renderer"))
}
fn block(value: Expr) -> Block {
    b().yield_(value)
}
fn st(node: StatementNode<Expr, Block>) -> Statement {
    Statement {
        origin: origin("renderer"),
        node,
    }
}
fn u() -> Type {
    Type::Integer(IntegerType::U64)
}
fn n(value: u64) -> Expr {
    e(ExprNode::Literal(Literal::Unsigned {
        value: value.into(),
        width: IntegerWidth::W64,
    }))
}
fn string(value: &str) -> Expr {
    e(ExprNode::Literal(Literal::String(value.into())))
}
fn bytes(value: &str) -> Expr {
    e(ExprNode::RetainedBytes(
        value.as_bytes().iter().map(|v| byte(*v)).collect(),
    ))
}
fn byte(value: u8) -> Expr {
    e(ExprNode::Literal(Literal::Unsigned {
        value: value.into(),
        width: IntegerWidth::W8,
    }))
}
fn op(operation: Primitive, left: Expr, right: Expr) -> Expr {
    e(ExprNode::Primitive {
        operation,
        operands: vec![left, right],
    })
}
fn eq(a: Expr, z: Expr) -> Expr {
    op(Primitive::Equal, a, z)
}
fn and(left: Expr, right: Expr) -> Expr {
    e(ExprNode::ShortCircuit {
        operation: LazyBoolean::And,
        left,
        right,
    })
}
fn choose(condition: Expr, yes: Expr, no: Expr) -> Expr {
    e(ExprNode::If {
        condition,
        then_block: block(yes),
        else_block: block(no),
    })
}
fn branch(condition: Expr, body: Block) -> Statement {
    st(StatementNode::Eval(e(ExprNode::If {
        condition,
        then_block: body,
        else_block: b().finish(),
    })))
}
fn field(value: Expr, symbol: &Symbol) -> Expr {
    e(ExprNode::Field {
        value,
        field: symbol.id.clone(),
    })
}
fn call(function: &SymbolId, args: Vec<Expr>) -> Expr {
    e(ExprNode::Call {
        function: function.clone(),
        type_arguments: vec![],
        receiver: None,
        arguments: args.into_iter().map(Argument::Value).collect(),
    })
}
fn cat(left: Expr, right: Expr) -> Expr {
    e(ExprNode::RetainedConcat { left, right })
}
fn join(parts: Vec<Expr>) -> Expr {
    parts.into_iter().reduce(cat).unwrap_or_else(|| bytes(""))
}
fn slice(value: Expr, offset: Expr, length: Expr) -> Expr {
    e(ExprNode::RetainedSlice {
        value,
        offset,
        length,
    })
}
fn len(value: Expr) -> Expr {
    e(ExprNode::BufferLength(value))
}
fn at(value: Expr, index: Expr) -> Expr {
    e(ExprNode::BufferRead { value, index })
}
fn ok(value: Expr) -> Expr {
    e(ExprNode::Ok {
        value,
        failure: Type::String,
    })
}
fn err(message: &str, success: Type) -> Expr {
    e(ExprNode::Err {
        value: string(message),
        success,
    })
}
fn outcome(ty: Type) -> Type {
    Type::outcome(ty, Type::String)
}
fn assign(symbol: &Symbol, value: Expr) -> Statement {
    st(StatementNode::Assign {
        place: symbol.place(),
        value,
    })
}

struct Build<'a> {
    r: &'a mut Recipe,
    s: &'a mut Symbols,
    functions: BTreeMap<String, Symbol>,
    result: Type,
}
impl Build<'_> {
    fn sym(&mut self, name: &str) -> Symbol {
        self.s.allocate(name, origin(name))
    }
    fn ty(&self, name: &str) -> Type {
        self.r.records[name].ty()
    }
    fn get(&self, name: &str, value: Expr, member: &str) -> Expr {
        let f = self.r.records[name]
            .fields
            .iter()
            .find(|f| f.symbol.label == member)
            .unwrap();
        field(value, &f.symbol)
    }
    fn def(
        &mut self,
        name: &str,
        types: Vec<Type>,
        result: Type,
        body: impl FnOnce(&mut Self, &Symbol, Vec<Symbol>) -> Block,
    ) {
        let f = self.sym(name);
        self.functions.insert(name.into(), f.clone());
        let ps: Vec<_> = types.iter().map(|_| self.sym("argument")).collect();
        let previous = std::mem::replace(&mut self.result, result.clone());
        let body = body(self, &f, ps.clone());
        self.result = previous;
        self.r.draft.functions.push(
            FunctionBuilder::new(
                f,
                Signature {
                    receiver: None,
                    parameters: ps
                        .into_iter()
                        .zip(types)
                        .map(|(symbol, ty)| Parameter {
                            symbol,
                            ty,
                            mode: ParameterMode::Value,
                        })
                        .collect(),
                    result: outcome(result),
                    effects: Effects {
                        may_trap: true,
                        ..Effects::default()
                    },
                },
                Implementation::Body(body),
            )
            .finish(),
        );
    }
    fn invoke(&self, name: &str, args: Vec<Expr>) -> Expr {
        call(&self.functions[name].id, args)
    }
    // Every helper propagates expected data/encoding failures explicitly.
    fn take(&mut self, f: &Symbol, value: Expr, generic_failure: bool) -> Expr {
        let yes = self.sym("success");
        let no = self.sym("failure");
        e(ExprNode::Match {
            value,
            arms: vec![
                Arm {
                    pattern: Pattern::Ok,
                    binding: Some(yes.clone()),
                    body: block(yes.read()),
                },
                Arm {
                    pattern: Pattern::Err,
                    binding: Some(no.clone()),
                    body: b()
                        .return_(
                            f.id.clone(),
                            if generic_failure {
                                err("invalid-text", self.result.clone())
                            } else {
                                e(ExprNode::Err {
                                    value: no.read(),
                                    success: self.result.clone(),
                                })
                            },
                        )
                        .finish(),
                },
            ],
        })
    }
    fn run(&mut self, f: &Symbol, name: &str, args: Vec<Expr>) -> Expr {
        let value = self.invoke(name, args);
        self.take(f, value, false)
    }
    fn codec(&mut self, f: &Symbol, name: &str, value: Expr) -> Expr {
        let id = self
            .r
            .byte_text
            .export_symbol(&byte_text::export(name))
            .unwrap();
        self.take(f, call(id, vec![value, n(u64::MAX)]), true)
    }
    fn optional(
        &mut self,
        value: Expr,
        none: Expr,
        render: impl FnOnce(&mut Self, Expr) -> Expr,
    ) -> Expr {
        let some = self.sym("some");
        let yes = render(self, some.read());
        e(ExprNode::Match {
            value,
            arms: vec![
                Arm {
                    pattern: Pattern::Some,
                    binding: Some(some),
                    body: block(yes),
                },
                Arm {
                    pattern: Pattern::None,
                    binding: None,
                    body: block(none),
                },
            ],
        })
    }
    fn array(
        &mut self,
        source: Expr,
        json: bool,
        render: impl FnOnce(&mut Self, Expr) -> Expr,
    ) -> Expr {
        self.array_separated(source, json, if json { "," } else { "" }, render)
    }
    fn array_separated(
        &mut self,
        source: Expr,
        json: bool,
        separator: &str,
        render: impl FnOnce(&mut Self, Expr) -> Expr,
    ) -> Expr {
        let out = self.sym("array");
        let item = self.sym("item");
        let label = self.sym("items");
        let first = self.sym("first");
        let value = render(self, item.read());
        let body = b()
            .statement(assign(
                &out,
                join(vec![
                    out.read(),
                    choose(first.read(), bytes(""), bytes(separator)),
                    value,
                ]),
            ))
            .assign(first.place(), e(ExprNode::Literal(Literal::Bool(false))))
            .finish();
        e(ExprNode::Block(
            b().variable(out.clone(), bytes(if json { "[" } else { "" }))
                .variable(first, e(ExprNode::Literal(Literal::Bool(true))))
                .statement(st(StatementNode::ForEach {
                    label,
                    item,
                    source,
                    body,
                }))
                .yield_(cat(out.read(), bytes(if json { "]" } else { "" }))),
        ))
    }
    fn object(&mut self, pairs: Vec<(&str, Expr)>) -> Expr {
        let mut parts = vec![bytes("{")];
        for (i, (key, value)) in pairs.into_iter().enumerate() {
            if i > 0 {
                parts.push(bytes(","));
            }
            parts.push(bytes(&format!("\"{key}\":")));
            parts.push(value);
        }
        parts.push(bytes("}"));
        join(parts)
    }
    fn json_string(&mut self, f: &Symbol, value: Expr) -> Expr {
        self.run(f, "quote", vec![value])
    }
    fn decimal(&mut self, f: &Symbol, value: Expr) -> Expr {
        self.run(f, "decimal", vec![value])
    }
    fn guard(&self, f: &Symbol, condition: Expr, message: &str) -> Statement {
        branch(
            condition,
            b().return_(f.id.clone(), err(message, self.result.clone()))
                .finish(),
        )
    }
}

pub(super) fn build(r: &mut Recipe, symbols: &mut Symbols) {
    let mut x = Build {
        r,
        s: symbols,
        functions: BTreeMap::new(),
        result: Type::Unit,
    };
    utilities(&mut x);
    sources(&mut x);
    json(&mut x);
    human(&mut x);
    for (public, internal) in [("render_human", "human_set"), ("render_json", "json_set")] {
        x.def(
            public,
            vec![
                x.ty("DiagnosticSet"),
                Type::sequence(x.ty("SourceSnapshot")),
            ],
            Type::String,
            |x, f, a| {
                let data = x.run(f, internal, vec![a[0].read(), a[1].read()]);
                let text = x.codec(f, "decode_utf8", data);
                block(ok(text))
            },
        );
        x.r.functions
            .insert(public.into(), x.functions[public].clone());
    }
    let console = x.sym("write_console");
    let text = x.sym("text");
    x.r.draft.functions.push(
        FunctionBuilder::new(
            console.clone(),
            Signature {
                receiver: None,
                parameters: vec![Parameter {
                    symbol: text.clone(),
                    ty: Type::String,
                    mode: ParameterMode::Value,
                }],
                result: Type::Unit,
                effects: Effects::default(),
            },
            Implementation::Body(b().write_line(text.read()).finish()),
        )
        .finish(),
    );
    x.r.functions.insert("write_console".into(), console);
}

fn utilities(x: &mut Build<'_>) {
    x.def("decimal", vec![u()], Type::RetainedBytes, |x, _, a| {
        let value = x.sym("number");
        let out = x.sym("digits");
        let label = x.sym("decimal digits");
        let digit = e(ExprNode::IntegerConvert {
            value: op(
                Primitive::CheckedAdd,
                n(48),
                op(Primitive::CheckedRemainder, value.read(), n(10)),
            ),
            to: IntegerType::U8,
        });
        b().variable(value.clone(), a[0].read())
            .variable(out.clone(), bytes(""))
            .statement(st(StatementNode::DoWhile {
                label,
                body: b()
                    .assign(
                        out.place(),
                        cat(e(ExprNode::RetainedBytes(vec![digit])), out.read()),
                    )
                    .assign(
                        value.place(),
                        op(Primitive::CheckedDivide, value.read(), n(10)),
                    )
                    .finish(),
                condition: op(Primitive::Greater, value.read(), n(0)),
            }))
            .yield_(ok(out.read()))
    });
    x.def(
        "quote",
        vec![Type::String],
        Type::RetainedBytes,
        |x, f, a| {
            let input = x.sym("utf8");
            let out = x.sym("quoted");
            let i = x.sym("index");
            let label = x.sym("escape");
            let c = x.sym("byte");
            let digits = bytes("0123456789abcdef");
            let v = e(ExprNode::IntegerConvert {
                value: c.read(),
                to: IntegerType::U64,
            });
            let escaped = choose(
                eq(c.read(), byte(b'"')),
                bytes("\\\""),
                choose(
                    eq(c.read(), byte(b'\\')),
                    bytes("\\\\"),
                    choose(
                        op(Primitive::Less, c.read(), byte(32)),
                        join(vec![
                            bytes("\\u00"),
                            slice(
                                digits.clone(),
                                op(Primitive::CheckedDivide, v.clone(), n(16)),
                                n(1),
                            ),
                            slice(digits, op(Primitive::CheckedRemainder, v, n(16)), n(1)),
                        ]),
                        e(ExprNode::RetainedBytes(vec![c.read()])),
                    ),
                ),
            );
            let encoded = x.codec(f, "encode_utf8", a[0].read());
            b().bind(input.clone(), encoded)
                .variable(out.clone(), bytes("\""))
                .variable(i.clone(), n(0))
                .statement(st(StatementNode::While {
                    label,
                    condition: op(Primitive::Less, i.read(), len(input.read())),
                    body: b()
                        .bind(c, at(input.read(), i.read()))
                        .assign(out.place(), cat(out.read(), escaped))
                        .assign(i.place(), op(Primitive::CheckedAdd, i.read(), n(1)))
                        .finish(),
                }))
                .yield_(ok(cat(out.read(), bytes("\""))))
        },
    );
}

// Source context is resolved by immutable snapshot key. Provenance validates
// the range, derives scalar coordinates, and constructs the full line location.
fn sources(x: &mut Build<'_>) {
    let loc_ty = x.r.provenance.location_type();
    x.r.record(
        x.s,
        "SourceContext",
        vec![
            ("location", loc_ty.clone()),
            ("line", Type::option(loc_ty.clone())),
        ],
    );
    x.def(
        "context",
        vec![loc_ty, Type::sequence(x.ty("SourceSnapshot"))],
        x.ty("SourceContext"),
        |x, f, a| {
            let l = x.r.provenance.clone();
            let snapshot = x.sym("snapshot");
            let label = x.sym("snapshots");
            let input = x.sym("source bytes");
            let validated = x.sym("validated location");
            let line = x.sym("source line");
            let start = x.sym("line start");
            let end = x.sym("line end");
            let scan = x.sym("line scan");
            let scan2 = x.sym("line end scan");
            let cr = x.sym("trim CRLF");
            let location = a[0].read();
            let range_start = field(location.clone(), &l.location_start);
            let range_end = field(location.clone(), &l.location_end);
            let record = |x: &Build<'_>, location, line| {
                let r = &x.r.records["SourceContext"];
                e(ExprNode::Record {
                    ty: r.ty(),
                    fields: vec![
                        (r.fields[0].symbol.id.clone(), location),
                        (r.fields[1].symbol.id.clone(), line),
                    ],
                })
            };
            let text_location = call(
                &l.text_location.id,
                vec![
                    field(location.clone(), &l.location_source),
                    input.read(),
                    range_start.clone(),
                    range_end,
                ],
            );
            let checked = x.take(f, text_location, false);
            let line_location = call(
                &l.text_location.id,
                vec![
                    field(location.clone(), &l.location_source),
                    input.read(),
                    start.read(),
                    end.read(),
                ],
            );
            let line_value = x.take(f, line_location, false);
            let invalid_bytes = x.guard(
                f,
                op(
                    Primitive::NotEqual,
                    field(validated.read(), &l.location_bytes),
                    field(location.clone(), &l.location_bytes),
                ),
                "source-snapshot-mismatch",
            );
            let body = b()
                .bind(
                    input.clone(),
                    x.get("SourceSnapshot", snapshot.read(), "input"),
                )
                .bind(validated.clone(), checked)
                .statement(invalid_bytes)
                .variable(start.clone(), n(0))
                .variable(end.clone(), range_start.clone())
                .statement(st(StatementNode::CountedLoop {
                    label: scan,
                    counter: cr.clone(),
                    initial: n(0),
                    condition: op(Primitive::Less, cr.read(), range_start),
                    step: CountedStep::Increment(1),
                    body: b()
                        .statement(branch(
                            eq(at(input.read(), cr.read()), byte(b'\n')),
                            b().assign(start.place(), op(Primitive::CheckedAdd, cr.read(), n(1)))
                                .finish(),
                        ))
                        .finish(),
                }))
                .statement(st(StatementNode::While {
                    label: scan2,
                    condition: and(
                        op(Primitive::Less, end.read(), len(input.read())),
                        op(
                            Primitive::NotEqual,
                            at(input.read(), end.read()),
                            byte(b'\n'),
                        ),
                    ),
                    body: b()
                        .assign(end.place(), op(Primitive::CheckedAdd, end.read(), n(1)))
                        .finish(),
                }))
                .statement(branch(
                    and(
                        op(Primitive::Less, end.read(), len(input.read())),
                        and(
                            op(Primitive::Greater, end.read(), start.read()),
                            eq(
                                at(
                                    input.read(),
                                    op(Primitive::CheckedSubtract, end.read(), n(1)),
                                ),
                                byte(b'\r'),
                            ),
                        ),
                    ),
                    b().assign(
                        end.place(),
                        op(Primitive::CheckedSubtract, end.read(), n(1)),
                    )
                    .finish(),
                ))
                .bind(line.clone(), line_value)
                .return_(
                    f.id.clone(),
                    ok(record(x, validated.read(), e(ExprNode::Some(line.read())))),
                )
                .finish();
            let matches = eq(
                x.get("SourceSnapshot", snapshot.read(), "source"),
                field(location.clone(), &l.location_source),
            );
            // Binary locations stay binary even if a snapshot is supplied.
            let binary = eq(
                field(location.clone(), &l.location_text),
                e(ExprNode::None(l.text_range_type())),
            );
            b().statement(branch(
                binary,
                b().return_(
                    f.id.clone(),
                    ok(record(
                        x,
                        location.clone(),
                        e(ExprNode::None(l.location_type())),
                    )),
                )
                .finish(),
            ))
            .statement(st(StatementNode::ForEach {
                label,
                item: snapshot,
                source: a[1].read(),
                body: b().statement(branch(matches, body)).finish(),
            }))
            .yield_(ok(record(
                x,
                location,
                e(ExprNode::None(l.location_type())),
            )))
        },
    );
}

fn json(x: &mut Build<'_>) {
    x.def(
        "json_position",
        vec![x.r.provenance.position_type()],
        Type::RetainedBytes,
        |x, f, a| {
            let l = x.r.provenance.clone();
            let pairs = [
                ("offset", l.position_offset),
                ("line", l.position_line),
                ("column", l.position_column),
            ]
            .into_iter()
            .map(|(name, symbol)| (name, x.decimal(f, field(a[0].read(), &symbol))))
            .collect();
            let value = x.object(pairs);
            block(ok(value))
        },
    );
    x.def(
        "json_location",
        vec![
            x.r.provenance.location_type(),
            Type::sequence(x.ty("SourceSnapshot")),
        ],
        Type::RetainedBytes,
        |x, f, a| {
            let l = x.r.provenance.clone();
            let ctx = x.sym("context");
            let resolved = x.run(f, "context", vec![a[0].read(), a[1].read()]);
            let loc = x.get("SourceContext", ctx.read(), "location");
            let source = x.json_string(f, field(loc.clone(), &l.location_source));
            let start = x.decimal(f, field(loc.clone(), &l.location_start));
            let end = x.decimal(f, field(loc.clone(), &l.location_end));
            let text = x.optional(field(loc, &l.location_text), bytes("null"), |x, range| {
                let start = x.run(
                    f,
                    "json_position",
                    vec![field(range.clone(), &l.text_start)],
                );
                let end = x.run(f, "json_position", vec![field(range, &l.text_end)]);
                x.object(vec![("start", start), ("end", end)])
            });
            let source_line = x.optional(
                x.get("SourceContext", ctx.read(), "line"),
                bytes("null"),
                |x, line| {
                    let text = x.codec(f, "decode_utf8", field(line, &l.location_bytes));
                    x.json_string(f, text)
                },
            );
            let value = x.object(vec![
                ("source", source),
                ("start", start),
                ("end", end),
                ("text", text),
                ("source_line", source_line),
            ]);
            b().bind(ctx, resolved).yield_(ok(value))
        },
    );
    // Records are serialized in model field order. Arrays preserve duplicates and
    // order, including named message arguments and repeated labels/edits.
    for name in [
        "MessageArg",
        "Message",
        "Label",
        "TextEdit",
        "SuggestedFix",
        "Diagnostic",
        "DiagnosticSet",
    ] {
        let fields = x.r.records[name].fields.clone();
        x.def(
            &format!("json_{name}"),
            vec![x.ty(name), Type::sequence(x.ty("SourceSnapshot"))],
            Type::RetainedBytes,
            |x, f, a| {
                let mut pairs = vec![];
                for member in fields {
                    let value = field_value_json(
                        x,
                        f,
                        field(a[0].read(), &member.symbol),
                        &member.ty,
                        a[1].read(),
                    );
                    pairs.push((member.symbol.label.clone(), value));
                }
                let value = x.object(
                    pairs
                        .iter()
                        .map(|(name, value)| (name.as_str(), value.clone()))
                        .collect(),
                );
                block(ok(value))
            },
        );
    }
    x.def(
        "json_set",
        vec![
            x.ty("DiagnosticSet"),
            Type::sequence(x.ty("SourceSnapshot")),
        ],
        Type::RetainedBytes,
        |x, f, a| {
            block(ok(x.run(
                f,
                "json_DiagnosticSet",
                vec![a[0].read(), a[1].read()],
            )))
        },
    );
}
fn field_value_json(x: &mut Build<'_>, f: &Symbol, value: Expr, ty: &Type, sources: Expr) -> Expr {
    match ty {
        Type::String => x.json_string(f, value),
        Type::Option(inner) => x.optional(value, bytes("null"), |x, value| {
            field_value_json(x, f, value, inner, sources)
        }),
        Type::Sequence(inner) => x.array(value, true, |x, value| {
            field_value_json(x, f, value, inner, sources)
        }),
        Type::Named(id) if *id == x.r.provenance.location.id => {
            x.run(f, "json_location", vec![value, sources])
        }
        Type::Named(id) => {
            let name =
                x.r.records
                    .iter()
                    .find(|(_, r)| r.symbol.id == *id)
                    .unwrap()
                    .0
                    .clone();
            x.run(f, &format!("json_{name}"), vec![value, sources])
        }
        _ => unreachable!("diagnostic JSON field"),
    }
}

fn human(x: &mut Build<'_>) {
    x.def(
        "human_location",
        vec![
            x.r.provenance.location_type(),
            Type::sequence(x.ty("SourceSnapshot")),
        ],
        Type::RetainedBytes,
        |x, f, a| {
            let l = x.r.provenance.clone();
            let ctx = x.sym("context");
            let resolved = x.run(f, "context", vec![a[0].read(), a[1].read()]);
            let loc = x.get("SourceContext", ctx.read(), "location");
            let source = x.codec(f, "encode_utf8", field(loc.clone(), &l.location_source));
            let start = x.decimal(f, field(loc.clone(), &l.location_start));
            let end = x.decimal(f, field(loc.clone(), &l.location_end));
            let coord = x.optional(
                field(loc, &l.location_text),
                join(vec![bytes(":bytes "), start, bytes(".."), end]),
                |x, range| {
                    let pos = field(range, &l.text_start);
                    let line = x.decimal(f, field(pos.clone(), &l.position_line));
                    let column = x.decimal(f, field(pos, &l.position_column));
                    join(vec![bytes(":"), line, bytes(":"), column])
                },
            );
            let line = x.optional(
                x.get("SourceContext", ctx.read(), "line"),
                bytes(""),
                |_, line| join(vec![bytes("\n  | "), field(line, &l.location_bytes)]),
            );
            b().bind(ctx, resolved)
                .yield_(ok(join(vec![bytes("  --> "), source, coord, line])))
        },
    );
    x.def(
        "human_diagnostic",
        vec![x.ty("Diagnostic"), Type::sequence(x.ty("SourceSnapshot"))],
        Type::RetainedBytes,
        |x, f, a| {
            let d = a[0].read();
            let sources = a[1].read();
            let severity = x.codec(f, "encode_utf8", x.get("Diagnostic", d.clone(), "severity"));
            let code = x.optional(
                x.get("Diagnostic", d.clone(), "code"),
                bytes(""),
                |x, value| {
                    let v = x.codec(f, "encode_utf8", value);
                    join(vec![bytes("["), v, bytes("]")])
                },
            );
            let message = x.get(
                "Message",
                x.get("Diagnostic", d.clone(), "message"),
                "fallback",
            );
            let message = x.codec(f, "encode_utf8", message);
            let primary = x.optional(
                x.get("Diagnostic", d.clone(), "primary"),
                bytes(""),
                |x, loc| {
                    let v = x.run(f, "human_location", vec![loc, sources.clone()]);
                    cat(bytes("\n"), v)
                },
            );
            let labels = x.array(
                x.get("Diagnostic", d.clone(), "labels"),
                false,
                |x, label| {
                    let location = x.run(
                        f,
                        "human_location",
                        vec![x.get("Label", label.clone(), "location"), sources.clone()],
                    );
                    let message =
                        x.optional(x.get("Label", label, "message"), bytes(""), |x, m| {
                            let v = x.codec(f, "encode_utf8", x.get("Message", m, "fallback"));
                            cat(bytes("\n  = "), v)
                        });
                    join(vec![bytes("\n"), location, message])
                },
            );
            let notes = x.array(x.get("Diagnostic", d.clone(), "notes"), false, |x, note| {
                let v = x.codec(f, "encode_utf8", x.get("Message", note, "fallback"));
                cat(bytes("\n  = note: "), v)
            });
            let fixes = x.array(x.get("Diagnostic", d, "fixes"), false, |x, fix| {
                let message = x.codec(
                    f,
                    "encode_utf8",
                    x.get(
                        "Message",
                        x.get("SuggestedFix", fix.clone(), "message"),
                        "fallback",
                    ),
                );
                let edits = x.array(x.get("SuggestedFix", fix, "edits"), false, |x, edit| {
                    let loc = x.run(
                        f,
                        "human_location",
                        vec![x.get("TextEdit", edit.clone(), "location"), sources.clone()],
                    );
                    let replacement = x.json_string(f, x.get("TextEdit", edit, "replacement"));
                    join(vec![
                        bytes("\n"),
                        loc,
                        bytes("\n  = replacement: "),
                        replacement,
                    ])
                });
                join(vec![bytes("\n  = help: "), message, edits])
            });
            block(ok(join(vec![
                severity,
                code,
                bytes(": "),
                message,
                primary,
                labels,
                notes,
                fixes,
            ])))
        },
    );
    x.def(
        "human_set",
        vec![
            x.ty("DiagnosticSet"),
            Type::sequence(x.ty("SourceSnapshot")),
        ],
        Type::RetainedBytes,
        |x, f, a| {
            let value = x.array_separated(
                x.get("DiagnosticSet", a[0].read(), "diagnostics"),
                false,
                "\n",
                |x, d| x.run(f, "human_diagnostic", vec![d, a[1].read()]),
            );
            block(ok(value))
        },
    );
}
