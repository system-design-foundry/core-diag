use core_diag::builder::{portable::*, *};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

fn build(c: &mut Command) {
    let result = c.output().expect("required native compiler unavailable");
    assert!(
        result.status.success(),
        "native build failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
fn run(c: &mut Command, dir: &Path) -> String {
    let mut child = c
        .stdout(fs::File::create(dir.join("stdout")).unwrap())
        .stderr(fs::File::create(dir.join("stderr")).unwrap())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > Duration::from_secs(60) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("native fixture timed out");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let stderr = fs::read_to_string(dir.join("stderr")).unwrap();
    assert!(status.success(), "native execution failed: {stderr}");
    assert!(
        stderr.is_empty(),
        "ordinary diagnostics wrote stderr: {stderr}"
    );
    fs::read_to_string(dir.join("stdout"))
        .unwrap()
        .replace("\r\n", "\n")
}
pub fn verify(checked: &TypeCheckedProgram, ids: &[FunctionInstance], expected: &str) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("target/rendering/rust");
    fs::create_dir_all(&dir).unwrap();
    let rust_plan = capability::plan_rust(
        checked,
        &Default::default(),
        byte_text::providers::rust_bindings(checked),
    )
    .unwrap();
    let lowered = lowering::lower_rust(&rust_plan).unwrap();
    let provider = byte_text::providers::rust_source(checked, &lowered).unwrap();
    let main: String = ids
        .iter()
        .map(|id| format!("{}();", lowered.function_name(id).unwrap()))
        .collect();
    fs::write(
        dir.join("main.rs"),
        format!(
            "{}\n{provider}\nfn main(){{{main}}}",
            rendering::render_rust(&lowered)
        ),
    )
    .unwrap();
    build(
        Command::new("rustc")
            .args(["--edition=2021", "-D", "warnings", "-C", "panic=unwind"])
            .arg(dir.join("main.rs"))
            .arg("-o")
            .arg(dir.join("program")),
    );
    assert_eq!(
        run(&mut Command::new(dir.join("program")), &dir),
        expected,
        "Rust"
    );
    for target in [Target::CSharp, Target::TypeScript, Target::Go] {
        let dir = root.join(format!("target/rendering/{target:?}"));
        fs::create_dir_all(&dir).unwrap();
        let plan = plan(
            checked,
            &Profile::new(target),
            byte_text::providers::portable_bindings(checked),
            Resources::new(),
        )
        .unwrap();
        let lowered = portable_lowering::lower(&plan).unwrap();
        let provider = byte_text::providers::portable_source(checked, &lowered).unwrap();
        let main: String = ids
            .iter()
            .map(|id| {
                let name = lowered.function_name(id).unwrap();
                match target {
                    Target::Go => format!("{name}()\n"),
                    _ => format!("{name}();"),
                }
            })
            .collect();
        let source = format!("{}\n{provider}", rendering::render_portable(&lowered));
        let result = match target {
            Target::CSharp => {
                fs::write(dir.join("Program.cs"), format!("{source}\npublic static partial class SdfProgram{{public static void Main(){{{main}}}}}")).unwrap();
                fs::write(dir.join("fixture.csproj"), "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework><Nullable>disable</Nullable><TreatWarningsAsErrors>true</TreatWarningsAsErrors></PropertyGroup></Project>").unwrap();
                fs::write(
                    dir.join("NuGet.Config"),
                    "<configuration><packageSources><clear /></packageSources></configuration>",
                )
                .unwrap();
                build(
                    Command::new("dotnet")
                        .args(["build", "--nologo", "--verbosity", "quiet"])
                        .current_dir(&dir)
                        .env("DOTNET_CLI_HOME", root.join("target/dotnet-home"))
                        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
                        .env("DOTNET_NOLOGO", "1"),
                );
                run(
                    Command::new("dotnet").arg(dir.join("bin/Debug/net10.0/fixture.dll")),
                    &dir,
                )
            }
            Target::TypeScript => {
                fs::write(dir.join("main.ts"), format!("{source}\n{main}")).unwrap();
                let compiler = std::env::var_os("CORE_DIAG_TSC").map(PathBuf::from).unwrap_or_else(|| root.join(".toolchains/provenance/.toolchains/builder-api/tooling/typescript/node_modules/typescript/bin/tsc"));
                assert!(
                    compiler.is_file(),
                    "install Builder's pinned TypeScript compiler or set CORE_DIAG_TSC"
                );
                build(
                    Command::new("node")
                        .arg(compiler)
                        .args([
                            "--strict",
                            "--noEmitOnError",
                            "--target",
                            "ES2020",
                            "--module",
                            "commonjs",
                        ])
                        .arg(dir.join("main.ts")),
                );
                run(Command::new("node").arg(dir.join("main.js")), &dir)
            }
            Target::Go => {
                fs::write(
                    dir.join("main.go"),
                    format!("{source}\nfunc main(){{{main}}}"),
                )
                .unwrap();
                build(
                    Command::new("go")
                        .args(["build", "-o"])
                        .arg(dir.join("program"))
                        .arg(dir.join("main.go"))
                        .env("GOTOOLCHAIN", "local")
                        .env("GOCACHE", root.join("target/go-cache")),
                );
                run(&mut Command::new(dir.join("program")), &dir)
            }
        };
        assert_eq!(result, expected, "{target:?}");
    }
}
