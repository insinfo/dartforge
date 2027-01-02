//! A function that JavaScript may get as it is checks its arguments on entry at
//! `-O1` and `-O2`, in the direct emitter and in the optimizing pipeline (JS58 in
//! `docs/PENDENCIAS.md`). The program `1031` of the
//! corpus has the right calls.

use std::path::Path;
use std::process::Command;

const EXPECTED: &str = "\
right: String, ran
top: threw
null: threw
missing: threw
optional: Stringintnull, ran
optional given: Stringintint, ran
optional wrong: threw
optional null: threw
optional nullable wrong: threw
named missing: threw
not tested: int, ran
object: threw
interop text: threw
interop object: other, ran
interop object wrong: threw
interop class: other, ran
interop class wrong: threw
extension type of a nullable: null, ran
extension type of a nullable wrong: threw
no value: threw
list: threw
function of JavaScript: other, ran
function: threw
trusted: int, ran
trusted in an extension: threw
trusted constructor: threw
static: threw
override: threw
constructor: threw
redirecting factory: threw
factory: threw
mixin application: threw
mixin application by its type: threw
two mixin applications: threw
factory to a mixin application: threw
super parameter: threw
covariant by the interface: threw
covariant: threw
next to a covariant: threw
object with call: threw
extension: threw
extension type: threw
static of an extension: threw
static of an extension type: threw
generic member of an extension type: null, ran
primary constructor: threw
generic primary constructor: threw
redirecting to a wider one: threw
second of a redirecting one: threw
named of a redirecting one: threw
redirecting extension type: threw
uninstantiated extension type: null
generic: null, ran
generic method: null, ran
generic closure: null, ran
generic without arguments: null, ran
generic instantiated: threw
generic method instantiated: threw
constructor of a generic class: threw
method of a generic class: threw
closure: threw
local: threw
async: threw
element: threw
list of functions: threw
converted: threw
converted and back: threw
";

/// One form of the language for each: all of them throw.
const FORMS: [&str; 20] = [
    "switch expression",
    "switch on a record",
    "field of an object pattern",
    "method of an object pattern",
    "list pattern",
    "pattern assignment",
    "spread",
    "spread of a class",
    "for-in of a class",
    "explicit instantiation",
    "generic redirecting factory",
    "tear-off of a generic redirecting factory",
    "call of a type parameter",
    "for in a list",
    "map with if",
    "map pattern",
    "cast pattern",
    "await for with a pattern",
    "for-in with a pattern",
    "nested switch with a type literal",
];

fn compile(source: &Path, out: &Path, level: &str, switches: &[(&str, &str)]) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
    command.arg(source).arg("-o").arg(out).arg(level);
    for (name, value) in switches {
        command.env(name, value);
    }
    let result = command.output().unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    std::fs::read_to_string(out).unwrap()
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn functions_given_to_javascript_check_their_arguments() {
    check("entry_checks", EXPECTED);
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn functions_that_lose_their_type_in_each_form_check_their_arguments() {
    let expected: String = (FORMS.iter().map(|f| format!("{f}: threw\n"))).collect();
    check("entry_checks_forms", &expected);
}

/// Without JavaScript to call them no function checks, and a call of a constructor pays
/// nothing when its tear-off goes to JavaScript.
#[test]
#[ignore = "requires Dart 3.6.2"]
fn what_javascript_does_not_call_checks_nothing() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let directory = std::env::temp_dir().join(format!("dartforge-calls-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let (source, out) = (directory.join("main.dart"), directory.join("out.js"));
    std::fs::write(
        &source,
        "class C {\n  C(this.s);\n  final String s;\n}\nint twice(int n) => n * 2;\n\
         void main() {\n  print([1].map(twice).map((int n) => n + 1).toList());\n  \
         print(['a'].map(C.new).first.s);\n}\n",
    )
    .unwrap();
    let text = compile(&source, &out, "-O1", &[]);
    let without = compile(
        &source,
        &out,
        "-O1",
        &[("DARTFORGE_JSPROD_ENTRY_CHECKS", "0")],
    );
    assert!(text == without);
    let text = compile(&programs.join("entry_checks.dart"), &out, "-O1", &[]);
    let (_, constructor) = text.split_once(".Made.new = function(s) {").unwrap();
    let (body, _) = constructor.split_once("}).prototype").unwrap();
    assert!(!body.contains("[_as]"), "{body}");
    let _ = std::fs::remove_dir_all(&directory);
}

fn check(name: &str, expected: &str) {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join(format!("{name}.dart"));
    let directory = std::env::temp_dir().join(format!("dartforge-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let out = directory.join("out.js");
    // `all` also checks the functions that only Dart calls: no right call throws.
    for level in ["-O1", "-O2"] {
        for checks in ["", "all"] {
            for ssa in ["0", "1"] {
                let mut switches = vec![("DARTFORGE_JSPROD_SSA", ssa)];
                if !checks.is_empty() {
                    switches.push(("DARTFORGE_JSPROD_ENTRY_CHECKS", checks));
                }
                compile(&source, &out, level, &switches);
                let run = Command::new("node").arg(&out).output().unwrap();
                let text = String::from_utf8(run.stdout).unwrap();
                assert_eq!(
                    text.replace("\r\n", "\n"),
                    expected,
                    "{level} {switches:?}: {}",
                    String::from_utf8_lossy(&run.stderr)
                );
                assert!(run.status.success(), "{level} {switches:?}");
            }
        }
    }
    // `-O3` and `-O4` trust the arguments, like dart2js.
    for level in ["-O3", "-O4"] {
        let with = compile(&source, &out, level, &[]);
        let without = compile(
            &source,
            &out,
            level,
            &[("DARTFORGE_JSPROD_ENTRY_CHECKS", "0")],
        );
        assert!(with == without, "{level}");
    }
    let _ = std::fs::remove_dir_all(&directory);
}
