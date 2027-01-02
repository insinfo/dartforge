//! `--legacy-browsers`: at every level, with and without the SSA backend, the
//! file has no syntax newer than ES2017 and the program prints what it prints
//! without the option; `globalThis` is defined before anything reads it, and
//! the option is the only thing that writes that definition.

use std::path::{Path, PathBuf};
use std::process::Command;

use oxc_ast::ast;
use oxc_ast_visit::{Visit, walk};

/// The syntax of ES2018 and later in a file, by name. `oxc`'s parser accepts
/// the newest edition whatever it is told, so each newer node is named here.
#[derive(Default)]
struct Newer(Vec<String>);

impl Newer {
    fn of(source: &str) -> Vec<String> {
        let allocator = oxc_allocator::Allocator::default();
        let parsed =
            oxc_parser::Parser::new(&allocator, source, oxc_span::SourceType::cjs()).parse();
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let mut found = Newer::default();
        found.visit_program(&parsed.program);
        if parsed.program.hashbang.is_some() {
            found.0.push("hashbang".into());
        }
        // Valid inside a string literal only since ES2019.
        if source.contains(['\u{2028}', '\u{2029}']) {
            found.0.push("raw line separator".into());
        }
        found.0.sort_unstable();
        found.0.dedup();
        found.0
    }
    fn add(&mut self, name: &str) {
        self.0.push(name.to_string());
    }
}

impl<'a> Visit<'a> for Newer {
    fn visit_logical_expression(&mut self, it: &ast::LogicalExpression<'a>) {
        if it.operator.is_coalesce() {
            self.add("??");
        }
        walk::walk_logical_expression(self, it);
    }
    fn visit_assignment_expression(&mut self, it: &ast::AssignmentExpression<'a>) {
        if it.operator.is_logical() {
            self.add(it.operator.as_str());
        }
        walk::walk_assignment_expression(self, it);
    }
    fn visit_chain_expression(&mut self, it: &ast::ChainExpression<'a>) {
        self.add("?.");
        walk::walk_chain_expression(self, it);
    }
    fn visit_object_expression(&mut self, it: &ast::ObjectExpression<'a>) {
        if it.properties.iter().any(|p| p.is_spread()) {
            self.add("object spread");
        }
        walk::walk_object_expression(self, it);
    }
    fn visit_object_pattern(&mut self, it: &ast::ObjectPattern<'a>) {
        if it.rest.is_some() {
            self.add("object rest");
        }
        walk::walk_object_pattern(self, it);
    }
    fn visit_object_assignment_target(&mut self, it: &ast::ObjectAssignmentTarget<'a>) {
        if it.rest.is_some() {
            self.add("object rest");
        }
        walk::walk_object_assignment_target(self, it);
    }
    fn visit_catch_clause(&mut self, it: &ast::CatchClause<'a>) {
        if it.param.is_none() {
            self.add("catch without a variable");
        }
        walk::walk_catch_clause(self, it);
    }
    fn visit_property_definition(&mut self, it: &ast::PropertyDefinition<'a>) {
        self.add("class field");
        walk::walk_property_definition(self, it);
    }
    fn visit_static_block(&mut self, it: &ast::StaticBlock<'a>) {
        self.add("static block");
        walk::walk_static_block(self, it);
    }
    fn visit_private_identifier(&mut self, _: &ast::PrivateIdentifier<'a>) {
        self.add("private name");
    }
    fn visit_big_int_literal(&mut self, _: &ast::BigIntLiteral<'a>) {
        self.add("BigInt literal");
    }
    fn visit_numeric_literal(&mut self, it: &ast::NumericLiteral<'a>) {
        if it.raw.is_some_and(|r| r.as_str().contains('_')) {
            self.add("numeric separator");
        }
    }
    fn visit_reg_exp_literal(&mut self, it: &ast::RegExpLiteral<'a>) {
        let flags = it.regex.flags.to_string();
        if flags.contains(['s', 'd', 'v']) {
            self.add("flag of a regular expression");
        }
        let pattern = it.regex.pattern.text.as_str();
        if pattern.contains("(?<") || flags.contains('u') && pattern.contains("\\p") {
            self.add("form of a regular expression");
        }
    }
    fn visit_function(&mut self, it: &ast::Function<'a>, flags: oxc_syntax::scope::ScopeFlags) {
        if it.r#async && it.generator {
            self.add("async generator");
        }
        walk::walk_function(self, it, flags);
    }
    fn visit_for_of_statement(&mut self, it: &ast::ForOfStatement<'a>) {
        if it.r#await {
            self.add("for await");
        }
        walk::walk_for_of_statement(self, it);
    }
    fn visit_import_expression(&mut self, it: &ast::ImportExpression<'a>) {
        self.add("import()");
        walk::walk_import_expression(self, it);
    }
}

#[test]
fn the_scan_names_each_newer_form() {
    for (source, name) in [
        ("a ?? b", "??"),
        ("a ??= b", "??="),
        ("a ||= b", "||="),
        ("a &&= b", "&&="),
        ("a?.b", "?."),
        ("({...a})", "object spread"),
        ("var {a, ...b} = c", "object rest"),
        ("({a, ...b} = c)", "object rest"),
        ("try {} catch {}", "catch without a variable"),
        ("class A { b = 1 }", "class field"),
        ("class A { static {} }", "static block"),
        ("class A { #b() {} }", "private name"),
        ("1n", "BigInt literal"),
        ("1_0", "numeric separator"),
        ("/a/s", "flag of a regular expression"),
        ("/(?<=a)b/", "form of a regular expression"),
        ("async function* a() {}", "async generator"),
        ("async () => { for await (a of b); }", "for await"),
        ("import('a')", "import()"),
        ("'\u{2028}'", "raw line separator"),
    ] {
        assert!(
            Newer::of(source).contains(&name.to_string()),
            "{source}: {:?}",
            Newer::of(source)
        );
    }
    let es2017 =
        "async (a, ...b) => { try { [...a] = b; a ** 2; f(...b,); } catch (_) {} `${a}`; /a/uy; }";
    assert_eq!(Newer::of(es2017), Vec::<String>::new());
}

/// The minifier writes none of them for the option's target, whatever the
/// shape it finds; for the default target it does.
#[test]
fn the_minifier_keeps_the_older_forms() {
    let source = "var a = f(), b = f(), c = f();\n\
        g(a != null ? a : b); g(a == null ? void 0 : a.x); g(a === null || a === void 0 ? b : a);\n\
        a || (a = b); a && (a = c); a != null || (a = b); if (a == null) a = c;\n\
        c.x || (c.x = b); a != null && a.y(); g(a == null ? void 0 : a[b](c));\n\
        try { f(); } catch (e) { g(b); }\n\
        g(Object.assign({}, a, {b: 1})); g(Math.pow(a, b)); g(a, b, c);";
    let names = dartforge_emit_js_production::properties::Names::default();
    let minify = |legacy: bool| {
        dartforge_emit_js_production::minify::minify_for(
            source,
            &names,
            legacy.then_some(&mut Default::default()),
        )
        .unwrap()
        .0
    };
    assert_eq!(Newer::of(&minify(true)), Vec::<String>::new());
    assert!(Newer::of(&minify(false)).len() >= 3, "{}", minify(false));
}

struct Output {
    directory: PathBuf,
}

impl Output {
    fn new(name: &str) -> Output {
        let directory = std::env::temp_dir().join(format!(
            "dartforge-legacy-browsers-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        Output { directory }
    }

    /// Compiles `source`; the main file and the texts of every file.
    fn compile(&self, source: &Path, flags: &[&str], ssa: bool) -> (PathBuf, Vec<String>) {
        let directory = self.directory.join(format!("{}-{ssa}", flags.concat()));
        std::fs::create_dir_all(&directory).unwrap();
        let main = directory.join("main.js");
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(source)
            .arg("-o")
            .arg(&main)
            .args(flags)
            .env("DARTFORGE_JSPROD_SSA", if ssa { "1" } else { "0" })
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{flags:?}: {}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let mut files: Vec<PathBuf> = std::fs::read_dir(&directory)
            .unwrap()
            .map(|f| f.unwrap().path())
            .collect();
        files.sort();
        let texts = files
            .iter()
            .map(|f| std::fs::read_to_string(f).unwrap())
            .collect();
        (main, texts)
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// Runs `file`, with `before` evaluated first.
fn run(file: &Path, before: &str) -> String {
    let run = Command::new("node")
        .arg("-e")
        .arg(format!("{before};require(process.argv[1])"))
        .arg(file)
        .output()
        .unwrap();
    assert!(
        run.status.success() && run.stderr.is_empty(),
        "{}: {}",
        file.display(),
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n")
}

/// As a browser: `self` is the global object. And as an old one, which has no
/// `globalThis`.
const BROWSER: &str = "globalThis.self=globalThis";
/// Neither has it the functions of `src/polyfills.rs` or lookbehind.
const OLD_BROWSER: &str = concat!(
    include_str!("polyfills/remove.js"),
    include_str!("regexp/refuse.js"),
    "globalThis.self=globalThis;delete self.globalThis"
);

/// The definitions do what the engine's own functions do, on every engine
/// that runs `polyfills/behavior.js`.
#[test]
#[ignore = "requires Node on PATH"]
fn the_polyfills_behave_like_the_functions_of_the_engine() {
    let node = |source: &str| {
        let run = Command::new("node").args(["-e", source]).output().unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        String::from_utf8(run.stdout).unwrap()
    };
    let behavior = include_str!("polyfills/behavior.js");
    let remove = include_str!("polyfills/remove.js");
    let prelude = dartforge_emit_js_production::polyfills::Cited::everything().prelude();
    assert_eq!(Newer::of(&prelude), Vec::<String>::new());
    let own = node(behavior);
    assert!(own.ends_with("end\n"));
    assert_eq!(node(&format!("{remove}{prelude}{behavior}")), own);
    assert_ne!(
        node(&format!(
            "{remove}{}",
            "console.log(Math.round(0.49999999999999994))"
        )),
        "0\n"
    );
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn rounding_and_trimming() {
    check("rounding", "corpus/js/483_rounding_and_trimming.dart", true);
}

/// The mark of a `late` local that takes `null`, and a list read whose index runs
/// a getter: neither needs `??`.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn late_locals_and_checked_reads() {
    check(
        "late",
        "corpus/js/1017_late_locals_that_hold_an_undefined_null.dart",
        true,
    );
    check(
        "getter",
        "corpus/js/1021_a_getter_runs_once_and_in_its_place.dart",
        true,
    );
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn regular_expressions_the_browser_refuses() {
    check("regexp", "corpus/js/484_regexp_lookbehind.dart", true);
}

/// Random expressions, flags and texts, against the `RegExp` of Node.
#[test]
#[ignore = "requires Node on PATH"]
fn the_regexp_engine_answers_like_the_one_of_node() {
    let run = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/regexp/fuzz.js"))
        .args(["1", "100000"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// The engine is only in the file of a program that may need it.
#[test]
#[ignore = "requires Dart 3.6.2"]
fn the_regexp_engine_goes_only_where_it_may_be_needed() {
    let output = Output::new("engine");
    let source = output.directory.join("engine.dart");
    for (expression, expected) in [
        ("RegExp(r'^\\d+$', multiLine: true)", false),
        ("RegExp(r'(?<!a)b')", true),
        ("RegExp(a.first)", true),
        ("a.map(RegExp.new).first", true),
    ] {
        std::fs::write(
            &source,
            format!("void main(List<String> a) => print({expression}.hasMatch('1'));\n"),
        )
        .unwrap();
        for level in ["-O1", "-O4"] {
            let (_, texts) = output.compile(&source, &[level, "--legacy-browsers"], false);
            let found = texts.iter().any(|t| t.contains("var dartforgeRegExp="));
            assert_eq!(found, expected, "{level} {expression}");
        }
    }
}

/// The program's own interop reaches the functions, by member and by
/// *string*; its members with the same names do not.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_functions_of_an_interop_program() {
    check(
        "interop",
        "crates/emit_js_production/tests/programs/legacy_interop.dart",
        false,
    );
}

/// A file only carries what it cites. Here each name of `src/polyfills.rs` is
/// one of the program's own: a method, a *getter*, a field, a static, a
/// top-level function, a named parameter and a record field. (No record field
/// is named `trim`: reading it keeps the `String.trim` of the SDK in the file,
/// which does call the one of the browser.)
#[test]
#[ignore = "requires Dart 3.6.2"]
fn a_program_without_them_has_no_polyfill() {
    let output = Output::new("none");
    let source = output.directory.join("none.dart");
    std::fs::write(
        &source,
        r"
class P {
  int at(int i) => i;
  int get flat => 1;
  int flatMap = 2;
  static int fromEntries(int x) => x + 3;
  static int queueMicrotask = 4;
  int trim({int trimEnd = 5}) => trimEnd;
  int get asyncIterator => 6;
}

class Q extends P {
  int at(int i) => i + 1;
  int get flat => 7;
  int trim({int trimEnd = 8}) => trimEnd + 1;
}

class Math {
  static int round(int x) => x + 1;
}

int trimStart(int x) => x + 9;
int queueMicrotask(int x) => x + 10;

void main(List<String> a) {
  final p = a.isEmpty ? P() : Q();
  p.flatMap += a.length;
  P.queueMicrotask += a.length;
  final r = (at: a.length, flat: 2, trimEnd: 3);
  print(p.at(2) + p.flat + p.flatMap + p.trim(trimEnd: a.length) + p.trim());
  print(p.asyncIterator + P.fromEntries(a.length) + P.queueMicrotask);
  print(Math.round(a.length) + trimStart(a.length) + queueMicrotask(1));
  print(r.at + r.flat + r.trimEnd);
}
",
    )
    .unwrap();
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in [false, true] {
            let (_, texts) = output.compile(&source, &[level, "--legacy-browsers"], ssa);
            for text in &texts {
                let start = "(function(){\"use strict\";function d(";
                let prelude = text.lines().find(|l| l.starts_with(start));
                assert_eq!(prelude, None, "{level} {ssa}");
            }
        }
    }
}

fn check(name: &str, source: &str, compare_with_vm: bool) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(source);
    let output = Output::new(name);
    let vm = compare_with_vm.then(|| {
        let vm = Command::new("dart")
            .args(["run", "--enable-asserts"])
            .arg(&source)
            .output()
            .unwrap();
        assert!(
            vm.status.success(),
            "{}",
            String::from_utf8_lossy(&vm.stderr)
        );
        String::from_utf8(vm.stdout).unwrap().replace("\r\n", "\n")
    });
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in [false, true] {
            let (plain, texts) = output.compile(&source, &[level], ssa);
            assert!(texts.iter().all(|t| !t.contains("typeof globalThis")));
            let expected = run(&plain, BROWSER);
            // `-O4` leaves the index range checks out.
            if let Some(vm) = &vm
                && level != "-O4"
            {
                assert_eq!(&expected, vm, "{level} {ssa}");
            }
            let (legacy, texts) = output.compile(&source, &[level, "--legacy-browsers"], ssa);
            for text in &texts {
                assert_eq!(Newer::of(text), Vec::<String>::new(), "{level} {ssa}");
            }
            assert!(texts.iter().any(|t| t.starts_with("typeof globalThis==")));
            assert_eq!(run(&legacy, OLD_BROWSER), expected, "{level} {ssa}");
        }
    }
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn null_aware_targets_are_evaluated_once() {
    check(
        "targets",
        "corpus/js/480_single_evaluation_of_null_aware_targets.dart",
        true,
    );
}

/// A constant has no place for a temporary, and the older form of its `??` writes
/// the left operand once too: a chain of 419 of them does not double the file at each one.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_chain_of_if_null_in_a_constant() {
    check("constants", "corpus/js/1394_long_constants.dart", true);
}

/// `dart:js_interop`, `BigInt`, typed data, regular expressions and
/// asynchronous generators: the parts of the SDK with JavaScript of their own.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_sdk_has_no_newer_syntax() {
    check(
        "sdk",
        "crates/emit_js_production/tests/programs/legacy_sdk.dart",
        true,
    );
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn only_the_own_sdk_has_the_option() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/js/480_single_evaluation_of_null_aware_targets.dart");
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .args(["-o", "unused.js", "--legacy-browsers", "--sdk-ddc"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--legacy-browsers"));
}
