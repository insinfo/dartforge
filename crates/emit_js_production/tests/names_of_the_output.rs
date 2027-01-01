//! A Dart member may have the name of anything the generated JavaScript uses:
//! a method of JavaScript in a template of the SDK (`every`), a helper of the
//! runtime (`mixinNew`), a table of it (`types`), a name the minifier chose. The
//! program is made from the names that the output of the same compiler has after
//! a dot, so it follows the emitter.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const SEED: &str = include_str!("programs/names_of_the_output_seed.dart");

/// Words that cannot be the name of a member, or that `Object` already has.
const NOT_MEMBERS: &str = "assert await break case catch class const continue default do else enum \
    extends false final finally for if in is new null rethrow return super switch this throw true \
    try var void while with yield Function factory operator get set static late external covariant \
    abstract int num dynamic hashCode toString runtimeType noSuchMethod";

fn run(command: &mut Command) -> String {
    let out = command.output().unwrap();
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "{command:?}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
}

/// Compiles `source` at `level` and gives the text of the output.
fn compile(source: &Path, level: &str, artifact: &Path) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .arg("-o")
        .arg(artifact)
        .arg(level)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{level}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    std::fs::read_to_string(artifact).unwrap()
}

fn node(artifact: &Path) -> String {
    run(Command::new("node")
        .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
        .arg(artifact))
}

/// The names after a dot in `js`, private ones aside.
fn names(js: &str, out: &mut BTreeSet<String>) {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    for piece in js.split('.').skip(1) {
        let name = piece.split(|c| !word(c)).next().unwrap_or("");
        if name.starts_with(|c: char| c.is_ascii_alphabetic())
            && !name.contains('$')
            && !NOT_MEMBERS.split_whitespace().any(|w| w == name)
        {
            out.insert(name.to_string());
        }
    }
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn members_named_like_the_output_keep_their_values() {
    let dir = std::env::temp_dir().join(format!("dartforge-output-names-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("main.dart");
    std::fs::write(&source, format!("{SEED}\nvoid main() => work();\n")).unwrap();
    let expected = run(Command::new("dart").arg("run").arg(&source));
    let mut found = BTreeSet::new();
    for level in ["-O1", "-O2"] {
        let artifact = dir.join("seed.js");
        names(&compile(&source, level, &artifact), &mut found);
        assert_eq!(node(&artifact), expected, "{level}");
    }
    for name in ["every", "types", "mixinNew", "registerExtension"] {
        assert!(found.contains(name), "{name} is not in the output");
    }
    assert!(found.len() > 700, "only {} names", found.len());

    // Each name is a field and a method, read, written and called through the
    // static type and through `dynamic`.
    let (mut fields, mut methods, mut uses) = (String::new(), String::new(), String::new());
    let mut total = 0;
    for (i, x) in found.iter().enumerate() {
        fields.push_str(&format!("  dynamic {x} = {i};\n"));
        methods.push_str(&format!("  num {x}([num v = {i}]) => v;\n"));
        uses.push_str(&format!(
            "  n += f.{x} as num; f.{x} = {i} + 1; n += d.{x} as num; n += g.{x}() + (e.{x}(2) as num);\n"
        ));
        total += 3 * i + 3;
    }
    let program = format!(
        "{SEED}\nclass NamedFields {{\n{fields}}}\nclass NamedMethods {{\n{methods}}}\n\
         Future<void> main() async {{\n  final f = NamedFields(), g = NamedMethods();\n  dynamic d = f, e = g;\n  num n = 0;\n\
         {uses}  print(n);\n  await work();\n}}\n"
    );
    std::fs::write(&source, program).unwrap();
    let expected = format!("{total}\n{expected}");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let artifact = dir.join("out.js");
        compile(&source, level, &artifact);
        assert_eq!(node(&artifact), expected, "{level}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
