//! Emit an executable that renders a diagnostic and sends it to stdout.
use core_diag::{builder::*, recipe, Recipe};
fn o() -> Origin {
    Origin::Synthetic("diagnostic example".into())
}
fn e(node: ExprNode<Expr, Block>) -> Expr {
    Expr::new(o(), node)
}
fn text(value: &str) -> Expr {
    e(ExprNode::Literal(Literal::String(value.into())))
}
fn n(value: u64, width: IntegerWidth) -> Expr {
    e(ExprNode::Literal(Literal::Unsigned {
        value: value.into(),
        width,
    }))
}
fn call(f: &Symbol, args: Vec<Expr>) -> Expr {
    e(ExprNode::Call {
        function: f.id.clone(),
        type_arguments: vec![],
        receiver: None,
        arguments: args.into_iter().map(Argument::Value).collect(),
    })
}
fn rec(r: &Recipe, name: &str, args: Vec<Expr>) -> Expr {
    call(&r.records[name].constructor, args)
}
fn seq(r: &Recipe, name: &str, values: Vec<Expr>) -> Expr {
    e(ExprNode::Sequence {
        item: r.records[name].ty(),
        values,
    })
}
fn b() -> BlockBuilder {
    BlockBuilder::new(o())
}
fn main() -> Result<(), Vec<Diagnostic>> {
    let target = std::env::args().nth(1).unwrap_or_else(|| "rust".into());
    let json = std::env::args().nth(2).is_some_and(|arg| arg == "json");
    let r = recipe();
    let module = ModuleKey::new("core-diag.example", "1");
    let mut symbols = Symbols::new(module.clone());
    let run = symbols.allocate("run", o());
    let location = symbols.allocate("location", o());
    let rendered = symbols.allocate("rendered", o());
    let failure = symbols.allocate("render failure", o());
    let source_failure = symbols.allocate("source failure", o());
    let input = e(ExprNode::RetainedBytes(
        "let answer = ?;\n"
            .bytes()
            .map(|v| n(v.into(), IntegerWidth::W8))
            .collect(),
    ));
    let source = text("example.src@1");
    let diagnostic = rec(
        &r,
        "Diagnostic",
        vec![
            text("error"),
            e(ExprNode::Some(text("E001"))),
            rec(
                &r,
                "Message",
                vec![
                    text("expected an expression"),
                    e(ExprNode::None(Type::String)),
                    seq(&r, "MessageArg", vec![]),
                ],
            ),
            e(ExprNode::Some(location.read())),
            seq(&r, "Label", vec![]),
            seq(&r, "Message", vec![]),
            seq(&r, "SuggestedFix", vec![]),
        ],
    );
    let set = rec(
        &r,
        "DiagnosticSet",
        vec![seq(&r, "Diagnostic", vec![diagnostic])],
    );
    let snapshots = seq(
        &r,
        "SourceSnapshot",
        vec![rec(
            &r,
            "SourceSnapshot",
            vec![source.clone(), input.clone()],
        )],
    );
    let emit = e(ExprNode::Match {
        value: call(
            &r.functions[if json { "render_json" } else { "render_human" }],
            vec![set, snapshots],
        ),
        arms: vec![
            Arm {
                pattern: Pattern::Ok,
                binding: Some(rendered.clone()),
                body: b()
                    .eval(call(&r.functions["write_console"], vec![rendered.read()]))
                    .finish(),
            },
            // Malformed snapshot/rendering input is an exceptional tool failure.
            Arm {
                pattern: Pattern::Err,
                binding: Some(failure.clone()),
                body: b().write_error(failure.read()).finish(),
            },
        ],
    });
    let body = e(ExprNode::Match {
        value: call(
            &r.provenance.text_location,
            vec![
                source,
                input,
                n(13, IntegerWidth::W64),
                n(14, IntegerWidth::W64),
            ],
        ),
        arms: vec![
            Arm {
                pattern: Pattern::Ok,
                binding: Some(location),
                body: b().eval(emit).finish(),
            },
            Arm {
                pattern: Pattern::Err,
                binding: Some(source_failure.clone()),
                body: b().write_error(source_failure.read()).finish(),
            },
        ],
    });
    let root = ProgramBuilder::new(module)
        .function(
            FunctionBuilder::new(
                run.clone(),
                Signature {
                    receiver: None,
                    parameters: vec![],
                    result: Type::Unit,
                    effects: Effects {
                        may_trap: true,
                        ..Effects::default()
                    },
                },
                Implementation::Body(b().eval(body).finish()),
            )
            .finish(),
        )
        .finish();
    let linked = Linker::new(root)
        .import(r.provenance.draft)
        .import(r.draft)
        .import_library(r.byte_text)
        .link()?;
    let id = FunctionInstance::monomorphic(linked.remap(&run.id).unwrap().clone());
    let checked = linked.check()?;
    if target == "rust" {
        let plan = capability::plan_rust(
            &checked,
            &Default::default(),
            byte_text::providers::rust_bindings(&checked),
        )?;
        let lowered = lowering::lower_rust(&plan)?;
        let provider =
            byte_text::providers::rust_source(&checked, &lowered).map_err(|d| vec![d])?;
        println!(
            "{}\n{provider}\nfn main(){{{}();}}",
            rendering::render_rust(&lowered),
            lowered.function_name(&id).unwrap()
        );
    } else {
        use portable::*;
        let target = match target.as_str() {
            "csharp" => Target::CSharp,
            "go" => Target::Go,
            "typescript" => Target::TypeScript,
            _ => {
                eprintln!("usage: render [rust|csharp|go|typescript] [json]");
                std::process::exit(2);
            }
        };
        let plan = plan(
            &checked,
            &Profile::new(target),
            byte_text::providers::portable_bindings(&checked),
            Resources::new(),
        )?;
        let lowered = portable_lowering::lower(&plan)?;
        let name = lowered.function_name(&id).unwrap();
        let provider =
            byte_text::providers::portable_source(&checked, &lowered).map_err(|d| vec![d])?;
        println!("{}\n{provider}", rendering::render_portable(&lowered));
        match target {
            Target::CSharp => println!(
                "public static partial class SdfProgram{{public static void Main(){{{name}();}}}}"
            ),
            Target::Go => println!("func main(){{{name}()}}"),
            Target::TypeScript => println!("{name}();"),
        }
    }
    Ok(())
}
