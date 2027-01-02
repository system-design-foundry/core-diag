# Core Diag

**Experimental. Breaking changes are expected.**

Target-neutral diagnostic data, human and JSON renderers, and a separate console
adapter, expressed as **Builder semantic recipes**. There is no handwritten
host-language diagnostic renderer. Builder generates Rust, C#, Go and TypeScript.

## Importing the recipe

`recipe()` returns the diagnostic draft, Provenance dependency, byte/text service
library, record/field/constructor handles, and public function handles:

```rust
use core_diag::{builder::*, recipe};
let r = recipe();
let root = ProgramBuilder::new(ModuleKey::new("example", "1")).finish();
let linked = Linker::new(root)
    .import(r.provenance.draft)
    .import(r.draft)
    .import_library(r.byte_text)
    .link()?;
let checked = linked.check()?;
# Ok::<(), Vec<Diagnostic>>(())
```

Build ordinary `ExprNode::Call` expressions against each record's `constructor`
and each entry in `functions`. Constructor arguments follow `fields` order. After
linking, resolve source symbol IDs through `LinkedProgram::remap`. Public records
and constructors are exported; renderer implementation helpers remain private.

Renderers require Builder's versioned UTF-8 byte/text services. Supply
`byte_text::providers::rust_bindings` / `portable_bindings` when planning, and
append the matching `rust_source` / `portable_source` when emitting. These are
Builder's existing text conversion providers, not native diagnostic renderers.
Custom providers can satisfy the same explicit service contracts.

## Model

Records are `MessageArg`, `Message`, `Label`, `TextEdit`, `SuggestedFix`,
`Diagnostic`, `DiagnosticSet`, and `SourceSnapshot`.

Messages carry fallback text, an optional catalog key and ordered named string
arguments. Diagnostics carry severity, optional code, message, optional primary
Provenance location, labels, notes and suggested fixes. Severity is an open string;
conventional values are `error`, `warning`, `info`, and `hint`. An absent primary
location supports project-wide diagnostics. Empty labels, notes and fixes are valid.
Edits use half-open Provenance locations and replacement strings; insertion uses
an empty range and deletion uses an empty replacement.

The model preserves supplied values, duplicates and sequence order. Construct
locations using Provenance's validated constructors. Core Diag does not apply
edits, detect edit conflicts, sort diagnostics, resolve message catalogs or
interpolate message arguments. Human rendering uses fallback text. JSON preserves
catalog keys and arguments. Arguments are currently strings.

## Renderers and console adapter

These signatures describe generated semantic functions, not Rust host functions:

```text
render_human(DiagnosticSet, Sequence<SourceSnapshot>) -> Outcome<String, String>
render_json(DiagnosticSet, Sequence<SourceSnapshot>)  -> Outcome<String, String>
write_console(String)                              -> Unit
```

Both renderers return strings without performing console or filesystem I/O.
Consumers can compare strings in tests, write files, or pass them to other tools.
The separate `write_console` adapter uses `BlockBuilder::write_line`, emitting the
string followed by a platform line terminator on stdout. Expected compiler
diagnostics use this adapter regardless of diagnostic severity. Exceptional tool
failures can be handled by the caller with `write_error`.

Human output contains severity, optional `[code]`, fallback message, primary
location, labeled locations, notes and suggested edits with quoted replacements.
Text locations use `source:line:column`; binary locations use half-open byte ranges.
Each available text excerpt shows the full first source line of the range,
without its LF/CRLF terminator. Multi-line ranges currently show that first line;
there is no caret, color, surrounding-line expansion or display-width projection.
Columns follow Provenance's one-based Unicode-scalar convention, not terminal
cells; tabs count as one scalar. Reports have no trailing newline. An empty
human diagnostic set renders as an empty string; consumers can omit emission of
empty reports if they do not want a blank console line.

JSON is a compact object with a `diagnostics` array. Diagnostic and message keys
follow the model field names; options become `null`, arrays preserve order and
duplicates. Locations contain `source`, `start`, `end`, `text` (start/end positions
with `offset`, `line`, `column`, or `null`), and `source_line` (string or `null`).
Retained range bytes are represented by their source offsets rather than a byte
array. Strings escape quotes, backslashes and every ASCII control, preserving
Unicode without normalization. Byte offsets are emitted as exact decimal UInt64
JSON numbers; tools using floating-point JSON numbers must handle large offsets
appropriately. Output has no trailing newline. Empty JSON is `{"diagnostics":[]}`.

## Source lines through Provenance

A `SourceSnapshot` contains `source: String` and `input: RetainedBytes`. The caller
supplies immutable, unique snapshot keys matching `Provenance.Location.source`;
keys identify revisions, not paths to open. Supply a distinct key per revision.
Locations retain only their selected bytes, so source snapshots are explicit inputs
when full lines are wanted. No implicit file loading or global source registry runs.

For a matching text snapshot, the recipe calls Provenance's `text_location` on the
original diagnostic range to validate UTF-8/boundaries and derive coordinates. It
checks the selected bytes against the location's retained bytes, scans for the
first line's LF/CRLF boundaries, and constructs that full line as another
Provenance text location. Both renderers use its retained bytes for the excerpt.
Coordinates come from the matched snapshot, rather than an independent coordinate
calculator. Labels and suggested edits follow the same process.

Missing snapshots preserve the supplied location metadata and omit the excerpt
(`source_line: null` in JSON). Binary locations retain byte coordinates and have
no text excerpt, even when a snapshot is available. Locations supplied without a
snapshot must already satisfy Provenance's constructor contract. Matching text
snapshots with invalid ranges, UTF-8 or boundaries return Provenance's error string;
a selected-byte mismatch returns `source-snapshot-mismatch`. Byte/text service
failures return `invalid-text`. Allocation and other target runtime traps retain
Builder's normal behavior. Render failures return no partial report.

Matching snapshot keys must denote the same immutable source: comparing selected
bytes cannot establish whole-snapshot identity. Duplicate keys are a caller contract
violation; lookup uses the first match. This initial implementation scans source
bytes per location and concatenates immutable output buffers; it does not claim
indexed lookup or optimized large-report performance.

The recipe library uses Chirp core and semantic linking through Provenance.
Consumers that need output planning and rendering can enable Core Diag’s `output`
feature. Tests and examples enable it through a development dependency; ordinary
recipe consumers do not depend on `chirp-output`.

## SONG source

The SONG implementation uses [the diagnostic model](song/model.song), the
[human renderer](song/human.song), the [JSON renderer](song/json.song), and
[source context resolution](song/source_context.song). Its build takes the
SONG Provenance core file as an explicit source input. The public rendering
functions take owned inputs, matching the Builder recipe's value parameters.
Both renderers assemble retained bytes with `Core.Bytes.Concat` and decode
the finished buffer. SONG calls Chirp's registered `Core.Bytes.EncodeUtf8`
and `Core.Bytes.DecodeUtf8` services and translates their typed failures to
`invalid-text`. The generated package includes the standard Chirp provider.

With a [built SONG compiler](https://github.com/system-design-foundry/song/blob/main/QuickStart.md)
and a checkout containing the SONG Provenance source, run these commands from
the Core Diag repository. The build writes the Rust crate under
`target/song-core-diag/song_output`.

```sh
/path/to/song/target/debug/song build /path/to/provenance/song/core.song song/*.song \
  --target rust --output target/song-core-diag
cargo build --offline --manifest-path target/song-core-diag/song_output/Cargo.toml
```

The conformance script builds in a temporary directory and tests the generated
Rust API, including exact renderer output and the console adapter.

```sh
python3 scripts/verify-song.py /path/to/song/target/debug/song \
  /path/to/provenance/song/core.song
```

The SONG path emits Rust and uses the same Chirp revision as the reference
recipes. The existing Builder recipe supplies Rust, C#, Go, and TypeScript.
Its `packaged_library()` entry point supplies the linked exports used by the
shared Rust backend comparison.

## Example and verification

Install Git, Python 3.11+, Rust/Cargo, .NET SDK 10, Go, and Node/npm. This
checkout acquires its pinned Provenance and Chirp sources from their public
repositories.

Provenance is pinned by full Git commit in `dependencies/provenance.json`, and its
Builder dependency selects the root `Cargo.toml` of its pinned Chirp checkout.
Acquisition creates isolated
checkouts under ignored `.toolchains/`, verifies exact identities, and fetches Builder's
retained native seed. It does not modify sibling development repositories. Existing
caches at a different revision or with source changes are rejected rather than reset.
Cargo.lock alone does not verify path dependency identities; run the checker before
building or testing.
The Cargo configuration gives test worker threads an 8 MiB stack for the large
semantic recipes in debug builds, matching ordinary CLI thread capacity.

From a fresh checkout:

```sh
python3 scripts/acquire-dependencies.py
python3 scripts/check-dependencies.py
npm ci --prefix .toolchains/provenance/.toolchains/builder-api/tooling/typescript
cargo fetch --locked
cargo test --offline --all-targets
cargo test --offline --doc
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
cargo run --offline --example render -- rust > target/example.rs
rustc --edition=2021 target/example.rs -o target/example
./target/example
```

The first Cargo run may need network access to populate the locked Rust dependency
cache; run `cargo fetch --locked` before the offline commands above. The
acquisition script also accepts `--provenance-source`, `--builder-source`, and
`--provenance-assets` for offline acquisition from verified local Git repositories
and the exact seed release assets.

The example accepts `rust`, `csharp`, `go`, or `typescript`, plus an optional `json`
argument. Its generated executable renders and writes an ordinary compiler error
to stdout. The two rendering steps remain separate semantic calls.

The conformance test compiles and executes generated programs on all four targets,
checking exact output, pure rendering, stdout routing and empty stderr. It covers
Unicode, CRLF/LF, empty/EOF and multi-line ranges, binary and missing sources,
invalid snapshots, optional fields, repeated values, controls and UInt64 limits.
Native compilers are required; missing tools fail the test. Use Builder's pinned
TypeScript installation, or set `CORE_DIAG_TSC` to its compiler JavaScript entrypoint.
Native build files stay under `target/`.

## License

Copyright 2026 Robert J Love.

Project source code is licensed under the [Apache License, Version 2.0](LICENSE).
Third-party components are subject to their own license terms.

## Native library packaging

The native library generator links Core Diag against the independently
generated Provenance interface and checks that both libraries use the same
runtime source. Run from the Core Diag checkout after acquiring its locked
dependencies:

```sh
mkdir -p target
cargo run --offline --locked --example generate -- \
  /absolute/path/to/provenance/generated target/core-diag-native
```

Use a fresh output directory. The generator emits Rust, C#, Go, and TypeScript
sources. The System Design Forge release tooling stages those sources for the
native registries and checks a separate consumer against the resulting
packages. [Native library release process](https://github.com/system-design-foundry/provenance/blob/main/docs/native-package-release.md)
