use core_diag::{builder::*, recipe};

#[test]
fn recipe_is_deterministic_and_imports_with_provenance() {
    let r = recipe();
    assert_eq!(r.draft, recipe().draft);
    let root = ProgramBuilder::new(ModuleKey::new("core-diag.test", "1")).finish();
    let linked = Linker::new(root)
        .import(r.provenance.draft)
        .import(r.draft)
        .import_library(r.byte_text)
        .link()
        .unwrap();
    for record in r.records.values() {
        assert!(linked.remap(&record.constructor.id).is_some());
    }
    linked.check().unwrap();
}
