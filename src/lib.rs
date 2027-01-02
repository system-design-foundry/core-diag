#![doc = include_str!("../README.md")]
//! Core Diag: diagnostic data and constructors expressed as Builder recipes.
//! Import both returned drafts before checking a consumer.
use builder::*;
pub use sdf_provenance::builder;
use std::collections::BTreeMap;
mod render;

/// A public record and its ordinary semantic constructor.
#[derive(Clone, Debug)]
pub struct Record {
    pub symbol: Symbol,
    pub fields: Vec<Field>,
    pub constructor: Symbol,
}
impl Record {
    pub fn ty(&self) -> Type {
        Type::Named(self.symbol.id.clone())
    }
}

/// Symbol handles for a deterministic recipe. Look up records by public name;
/// remap symbols after linking, as with any Builder module.
#[derive(Clone, Debug)]
pub struct Recipe {
    pub draft: DraftProgram,
    pub provenance: sdf_provenance::Library,
    pub records: BTreeMap<String, Record>,
    /// Byte/text services required by the renderer recipes. Import with
    /// `Linker::import_library`, and supply Builder's byte/text provider bindings.
    pub byte_text: LibraryDraft,
    /// `render_human`, `render_json`, and the independent `write_console` adapter.
    pub functions: BTreeMap<String, Symbol>,
}
fn origin(label: &str) -> Origin {
    Origin::Synthetic(format!("core-diag: {label}"))
}
impl Recipe {
    fn record(&mut self, symbols: &mut Symbols, name: &str, fields: Vec<(&str, Type)>) -> Type {
        let symbol = symbols.allocate(name, origin(name));
        let fields: Vec<Field> = fields
            .into_iter()
            .map(|(name, ty)| Field {
                symbol: symbols.allocate(name, origin(name)),
                ty,
            })
            .collect();
        let constructor = symbols.allocate(format!("make_{name}"), origin(name));
        let parameters: Vec<Parameter> = fields
            .iter()
            .map(|field| Parameter {
                symbol: symbols.allocate(&field.symbol.label, origin("parameter")),
                ty: field.ty.clone(),
                mode: ParameterMode::Value,
            })
            .collect();
        let ty = Type::Named(symbol.id.clone());
        let value = Expr::new(
            origin(name),
            ExprNode::Record {
                ty: ty.clone(),
                fields: fields
                    .iter()
                    .zip(&parameters)
                    .map(|(f, p)| (f.symbol.id.clone(), p.symbol.read()))
                    .collect(),
            },
        );
        self.draft.types.push(TypeDeclaration {
            symbol: symbol.clone(),
            parameters: vec![],
            generic_contract: Default::default(),
            body: TypeBody::Record(fields.clone()),
        });
        self.draft.functions.push(
            FunctionBuilder::new(
                constructor.clone(),
                Signature {
                    receiver: None,
                    parameters,
                    result: ty.clone(),
                    effects: Effects::default(),
                },
                Implementation::Body(BlockBuilder::new(origin(name)).yield_(value)),
            )
            .finish(),
        );
        self.records.insert(
            name.into(),
            Record {
                symbol,
                fields,
                constructor,
            },
        );
        ty
    }
}

/// Build the diagnostic model. Constructors preserve supplied values and order.
/// Locations should come from Provenance's checked location constructors.
pub fn recipe() -> Recipe {
    recipe_at(
        ModuleKey::new("sdf.core-diag", "0.1.0"),
        sdf_provenance::library(),
    )
}

/// Publish the recipe as a linked library using Provenance's packaged identity.
pub fn packaged_library() -> LibraryDraft {
    use libraries::{LibraryBuilder, ModulePath};
    let key = LibraryKey::new("sdf.core-diag", "0.1.0");
    let path = ModulePath::root();
    let recipe = recipe_at(key.module_key(&path), sdf_provenance::packaged_symbols());
    let mut library = LibraryBuilder::new(key)
        .dependency(sdf_provenance::library_key())
        .dependency(byte_text::key());
    for record in recipe.records.values() {
        for symbol in [&record.symbol, &record.constructor] {
            library = library.export([symbol.label.clone()], symbol.id.clone());
        }
    }
    for symbol in recipe.functions.values() {
        library = library.export([symbol.label.clone()], symbol.id.clone());
    }
    library.module(path, recipe.draft).finish()
}

fn recipe_at(module: ModuleKey, provenance: sdf_provenance::Library) -> Recipe {
    let mut symbols = Symbols::new(module.clone());
    let mut r = Recipe {
        draft: ProgramBuilder::new(module).finish(),
        provenance,
        records: BTreeMap::new(),
        byte_text: byte_text::library(),
        functions: BTreeMap::new(),
    };
    let arg = r.record(
        &mut symbols,
        "MessageArg",
        vec![("name", Type::String), ("value", Type::String)],
    );
    let message = r.record(
        &mut symbols,
        "Message",
        vec![
            ("fallback", Type::String),
            ("key", Type::option(Type::String)),
            ("arguments", Type::sequence(arg)),
        ],
    );
    let location = r.provenance.location_type();
    let label = r.record(
        &mut symbols,
        "Label",
        vec![
            ("location", location.clone()),
            ("message", Type::option(message.clone())),
        ],
    );
    let edit = r.record(
        &mut symbols,
        "TextEdit",
        vec![
            ("location", location.clone()),
            ("replacement", Type::String),
        ],
    );
    let fix = r.record(
        &mut symbols,
        "SuggestedFix",
        vec![
            ("message", message.clone()),
            ("edits", Type::sequence(edit)),
        ],
    );
    let diagnostic = r.record(
        &mut symbols,
        "Diagnostic",
        vec![
            ("severity", Type::String),
            ("code", Type::option(Type::String)),
            ("message", message.clone()),
            ("primary", Type::option(location)),
            ("labels", Type::sequence(label)),
            ("notes", Type::sequence(message)),
            ("fixes", Type::sequence(fix)),
        ],
    );
    r.record(
        &mut symbols,
        "DiagnosticSet",
        vec![("diagnostics", Type::sequence(diagnostic))],
    );
    r.record(
        &mut symbols,
        "SourceSnapshot",
        vec![("source", Type::String), ("input", Type::RetainedBytes)],
    );
    render::build(&mut r, &mut symbols);
    r.records.remove("SourceContext");
    for record in r.records.values() {
        r.draft.exports.push(record.symbol.id.clone());
        r.draft.exports.push(record.constructor.id.clone());
    }
    r.draft
        .exports
        .extend(r.functions.values().map(|f| f.id.clone()));
    r
}
