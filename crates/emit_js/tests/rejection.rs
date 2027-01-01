//! The programs the JS compilers refuse are the ones the CFE refuses.
//!
//! `rejection/cfe_3_6_2.txt` has programs with the verdict the official compiler
//! gave them. The ones it accepts must pass with no error, which matters more
//! than the rest: they are the programs an analyzer-like checker would refuse.
//! What comes after a line `// lib.dart` is the library `lib.dart` of the program.
//!
//! The verdicts of `rejection/specification.txt` are those of the language
//! specification and of `dart analyze`; those of `rejection/interop_3_6_2.txt`,
//! with the messages, are those of dart2js.

use dartforge_elements::model::LibraryId;
use dartforge_elements::sdk::SdkLayout;
use dartforge_emit_js::rejection::{self, CompileError};
use dartforge_types::{CoreTypes, TypeTable};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[path = "rejection/integer_literals.rs"]
mod integer_literals;

/// The errors of `files`, loaded as the roots of one program for the web or for
/// a native target.
fn errors(files: &[PathBuf], web: bool) -> Vec<CompileError> {
    errors_and_warnings(files, web, None).0
}

/// [`errors`] with the packages of a `package_config.json`, and the warnings.
fn errors_and_warnings(
    files: &[PathBuf],
    web: bool,
    packages: Option<&Path>,
) -> (Vec<CompileError>, Vec<String>) {
    let sdk = SdkLayout::load(&SdkLayout::discover().expect("an SDK"), "dartdevc").unwrap();
    let mut interner = dartforge_intern::Interner::new();
    let roots: Vec<&Path> = files.iter().map(PathBuf::as_path).collect();
    let (program, load) = dartforge_elements::load::load_lenient_entries(
        &roots,
        &sdk,
        packages,
        &mut interner,
        None,
        None,
        None,
    );
    let mut table = TypeTable::new();
    table.for_compile = true;
    table.web_target = web;
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, diags, units) =
        dartforge_types::resolve_outline_with_units(&program, &interner, &mut table, &core);
    let user: Vec<LibraryId> = (0..program.libraries.len() as u32)
        .map(LibraryId)
        .filter(|l| !program.library(*l).is_sdk)
        .collect();
    let (bodies, body_diags, body_units) = dartforge_types::infer_library_bodies_with_units(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &user,
        true,
    );
    let typed = (units.iter().map(|u| Some(*u)).zip(diags))
        .chain(body_units.iter().copied().zip(body_diags))
        .collect();
    let mut found = rejection::load_errors(&program, &load);
    let mut analyzed = rejection::Analyzed {
        program: &program,
        interner: &interner,
        table: &mut table,
        core: &core,
        outline: &outline,
        bodies: &bodies,
        libraries: &user,
        inferred: &user.iter().copied().collect(),
        bounds: None,
    };
    let (errors, warnings) = rejection::check(&mut analyzed, typed, 0);
    found.extend(errors);
    (found, warnings.of_the_checks(&program).collect())
}

fn check(cases: &str) -> usize {
    let tmp = tempfile::tempdir().unwrap();
    // Errors carry the canonical path of their file.
    let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
    let packages = dir.join("package_config.json");
    std::fs::create_dir_all(dir.join("js/lib")).unwrap();
    // `package:js` 0.7, which only exports the annotations of the SDK.
    std::fs::write(
        dir.join("js/lib/js.dart"),
        "export 'dart:_js_annotations' show JS, anonymous, staticInterop, trustTypes, JSExport;\n\
         export 'dart:js_util' show allowInterop, allowInteropCaptureThis;\n",
    )
    .unwrap();
    std::fs::write(
        &packages,
        r#"{"configVersion": 2, "packages": [{"name": "js", "rootUri": "js", "packageUri": "lib/", "languageVersion": "3.1"}]}"#,
    )
    .unwrap();
    let mut files = Vec::new();
    let mut verdicts = Vec::new();
    for (i, case) in cases.split("\n=== ").skip(1).enumerate() {
        let (verdict, source) = case.split_once('\n').unwrap();
        let file = dir.join(format!("case_{i}.dart"));
        let library = format!("case_{i}_lib.dart");
        let main = match source.split_once("// lib.dart\n") {
            Some((main, text)) => {
                std::fs::write(dir.join(&library), text).unwrap();
                main.replace("lib.dart", &library)
            }
            None => source.to_string(),
        };
        std::fs::write(&file, main).unwrap();
        files.push(file);
        verdicts.push((verdict, source));
    }
    let mut found: HashMap<String, Vec<CompileError>> = HashMap::new();
    let (errors, warnings) = errors_and_warnings(&files, true, Some(&packages));
    for e in errors {
        found.entry(e.file.clone()).or_default().push(e);
    }
    let mut wrong = Vec::new();
    for (file, (verdict, source)) in files.iter().zip(&verdicts) {
        let ours = found.remove(&*file.to_string_lossy()).unwrap_or_default();
        // A refused program may have errors in its library `lib.dart` too.
        let library = format!("{}_lib.dart", file.file_stem().unwrap().to_string_lossy());
        if !matches!(verdict.split(' ').next(), Some("accepted" | "missed")) {
            found.remove(&*file.with_file_name(library).to_string_lossy());
        }
        let as_expected = match verdict.split(' ').next() {
            Some("accepted" | "missed") => ours.is_empty(),
            Some("refused") => !ours.is_empty(),
            // A program of many independent errors: none of the lines escapes.
            Some("every") => (verdict.split(' ').skip(1))
                .all(|l| ours.iter().any(|e| e.line == l.parse::<usize>().unwrap())),
            _ => panic!("unknown verdict {verdict}"),
        };
        // The lines `//!` are messages of the official compiler: among ours, or
        // exactly ours when they begin with a place (`3:12: `).
        let official: Vec<&str> = (source.lines())
            .filter_map(|l| l.strip_prefix("//! "))
            .collect();
        let placed = official
            .iter()
            .any(|text| text.starts_with(|c: char| c.is_ascii_digit()));
        let mut said =
            (official.iter()).all(|text| placed || ours.iter().any(|e| e.message.contains(text)));
        if placed {
            let mut ours: Vec<String> = (ours.iter())
                .map(|e| format!("{}:{}: {}", e.line, e.column, e.message))
                .collect();
            // `path:3:12: Warning: message` and the line of the source.
            let path = format!("{}:", file.to_string_lossy());
            ours.extend(
                (warnings.iter())
                    .filter_map(|w| w.lines().next()?.strip_prefix(&path).map(str::to_string)),
            );
            let mut official: Vec<String> = official.iter().map(|t| t.to_string()).collect();
            ours.sort();
            official.sort();
            said = ours == official;
        }
        if !as_expected || !said {
            let ours: Vec<String> = ours.iter().map(CompileError::headline).collect();
            wrong.push(format!("{verdict}:\n{source}\nours: {ours:#?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    // `package:js` exports a library that only the SDK's own packages may.
    // The path is a key here: on Windows, `join("js/lib")` would keep the `/`.
    let js = dir.join("js").join("lib").join("js.dart");
    if let Some(js) = found.get_mut(&*js.to_string_lossy()) {
        js.retain(|e| !rejection::is_internal_library(e));
    }
    found.retain(|_, errors| !errors.is_empty());
    assert!(found.is_empty(), "errors outside the cases: {found:#?}");
    verdicts.len()
}

#[test]
fn what_the_specification_forbids_is_refused() {
    with_a_large_stack(|| assert!(check(include_str!("rejection/specification.txt")) >= 6));
}

#[test]
fn the_verdicts_are_the_cfes() {
    with_a_large_stack(|| {
        let cases = check(include_str!("rejection/cfe_3_6_2.txt"));
        assert!(cases > 400, "only {cases} cases");
    });
}

#[test]
fn the_rules_of_interop_are_those_of_dart2js() {
    with_a_large_stack(|| {
        let cases = check(include_str!("rejection/interop_3_6_2.txt"));
        assert!(cases > 380, "only {cases} cases");
    });
}

fn with_a_large_stack(test: fn()) {
    // The inference of the batch recurses more than a test thread's stack holds.
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn prefixed_enum_constants_in_constructor_initializers() {
    let dir = tempfile::tempdir().unwrap();
    let main = dir.path().join("main.dart");
    std::fs::write(
        dir.path().join("flag.dart"),
        "enum Flag { off, on }
         typedef State = Flag;
         extension Ext on Flag { static Flag first() => Flag.off; }",
    )
    .unwrap();
    std::fs::write(
        &main,
        "import 'flag.dart' as p;
         class Holder {
           final List<p.Flag> flags;
           final p.Flag Function() first;
           const Holder() : flags = p.State.values, first = p.Ext.first;
         }
         void main() { const h = Holder(); print(h.flags); }",
    )
    .unwrap();
    for web in [true, false] {
        let found = errors(std::slice::from_ref(&main), web);
        assert!(found.is_empty(), "{found:?}");
    }
}

/// A part has the import prefixes of its library, the deferred ones too (the
/// lines are those of the CFE and of `dart analyze` 3.6.2).
#[test]
fn a_part_sees_the_deferred_prefixes_of_its_library() {
    with_a_large_stack(|| {
        let tmp = tempfile::tempdir().unwrap();
        let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
        let write = |name: &str, text: &str| {
            std::fs::write(dir.join(name), text).unwrap();
            dir.join(name)
        };
        write(
            "lib.dart",
            "class C { final int a; const C(this.a); static const k = 4; }\nconst c = C(0);\n",
        );
        let main = write(
            "main.dart",
            "import 'lib.dart' deferred as d;\nimport 'lib.dart' as p;\npart 'part.dart';\nvoid main() => g();\n",
        );
        let part = write(
            "part.dart",
            "part of 'main.dart';\n@d.c\n@p.c\nvoid g([Object? x = d.c, Object? y = const d.C(1)]) {\n  const z = d.C.k;\n  print(const [d.C(1), p.C(2)]);\n  print([x, y, z, d.C(1), d.c]);\n}\nclass H {\n  const H() : f = d.c, g = p.c;\n  final Object f, g;\n}\n",
        );
        let found = errors(&[main], true);
        let mut lines: Vec<usize> = found.iter().map(|e| e.line).collect();
        lines.sort_unstable();
        assert!(
            found.iter().all(|e| e.file == part.to_string_lossy()) && lines == [2, 4, 4, 5, 6, 10],
            "{:#?}",
            found.iter().map(CompileError::headline).collect::<Vec<_>>()
        );
    });
}

/// A name that two imports bring in with different elements is an error
/// wherever it is written, and none where it is not used or means another one.
/// The verdicts are those of the CFE 3.6.2.
fn ambiguous_names() {
    const FIRST: &str = "class Amb {}\nclass AmbG<T> {}\ntypedef AmbT = int;\n\
        int ambF() => 1;\nint ambV = 1;\nmixin AmbM {}\n\
        extension AmbE on int { int get q => 1; }\n\
        class AmbK { const AmbK(); static int s = 1; static void m() {} }\n\
        enum AmbN { a }\nclass Error {}\n";
    const REFUSED: &[&str] = &[
        "typedef X = Amb;",
        "class X<T extends Amb> {}",
        "class X { X(Amb a); }",
        "class X { Amb? a; }",
        "class X { factory X() = Amb; }",
        "class X extends Amb {}",
        "class X implements Amb {}",
        "class X with AmbM {}",
        "mixin X on Amb {}",
        "extension X on Amb {}",
        "extension type X(Amb a) {}",
        "Amb? x;",
        "Amb? x() => null;",
        "void x(Amb a) {}",
        "@AmbK() class X {}",
        "@ambV class X {}",
        "@AmbK.s class X {}",
        "class X<T> { @AmbK() void m(@AmbK() int a) {} }",
        "void x() { @AmbK() int a = 1; print(a); }",
        "x() { print(1 as Amb); }",
        "x() { print(1 is Amb); }",
        "x() { print(1 is! Amb?); }",
        "x() { print([] is List<Amb>); }",
        "x(Object o) { if (o is Amb) print(o); }",
        "x(o) { try { o(); } on Amb catch (_) {} }",
        "x() => (Amb a) => a;",
        "x(o) { for (Amb a in o) { print(a); } }",
        "x() { void Function(Amb)? a; print(a); }",
        "x() { (Amb, int)? a; print(a); }",
        "x() { late Amb a; }",
        "x() => <Amb>[];",
        "x() => <Amb, int>{};",
        "x() { List<Amb> a = []; print(a); }",
        "x() { Amb a() => throw 1; print(a); }",
        "x() { void a(Amb b) {} print(a); }",
        "x() { void a<T extends Amb>() {} print(a); }",
        "x(f) => f<Amb>();",
        "x(o) { if (o case Amb()) {} }",
        "x(o) { if (o case Amb a) { print(a); } }",
        "x(o) { if (o case _ as Amb) {} }",
        "x(o) { switch (o) { case ambV: } }",
        "x(o) => switch (o) { AmbN.a => 1, _ => 2 };",
        "x(o) { if (o case AmbK.s) {} }",
        "x() => Amb;",
        "x() => AmbT;",
        "x() => Amb();",
        "x() => new Amb();",
        "x() => const AmbK();",
        "x() => AmbG<int>();",
        "x() => new AmbG<int>();",
        "x() => AmbK.new;",
        "x() => AmbK.s;",
        "x() { AmbK.s = 1; }",
        "x() { AmbK.m(); }",
        "x() => AmbN.a;",
        "x() => AmbE(1).q;",
        "x() => ambF();",
        "x() => ambF;",
        "x() => ambV;",
        "x() { ambV = 1; }",
        "x() { ambV++; }",
        "x() { ambV += 1; }",
        "x() => '$ambV';",
        "x() => p.Amb();",
        "x() => 1 is p.Amb;",
        "x() => p.AmbK.s;",
        "x() { p.ambV = 1; }",
        "x() => p.ambF();",
        "@p.AmbK() class X {}",
        "class X { factory X() = p.Amb; }",
        "p.Amb? x;",
        "typedef X = List<p.Amb>;",
        "class X<T extends p.Amb> {}",
        "class X { p.Amb? x(p.Amb a) => null; }",
        "class X extends p.Amb {}",
        "class X = Object with p.AmbM;",
        "extension X on p.Amb {}",
        "(p.Amb, int)? x;",
    ];
    const ACCEPTED: &[&str] = &[
        "x() => 1;",
        "class Amb {} x(Amb a) => Amb() is Amb ? <Amb>[a] : [AmbS()]; class AmbS {}",
        "class X<Amb> { Amb? a; bool m(o) => o is Amb; }",
        "x() { int Amb = 1; print(Amb); }",
        "x(o) => o.Amb;",
        "x() { Amb: while (true) { break Amb; } }",
        "x({int? Amb}) => Amb; y() => x(Amb: 1);",
        "class X { static int ambV = 1; int m() => ambV; int ambF() => ambF(); }",
        "enum X { ambV; x() => ambV; }",
        "x() { try {} on Error {} }",
        "x() => p.Error();",
        "x() => ArgumentError() is Error;",
    ];
    let tmp = tempfile::tempdir().unwrap();
    let dir = dartforge_elements::config::canonicalize(tmp.path()).unwrap();
    std::fs::write(
        dir.join("first.dart"),
        FIRST.replace("class Error {}\n", ""),
    )
    .unwrap();
    std::fs::write(dir.join("second.dart"), FIRST).unwrap();
    let snippets = (REFUSED.iter().map(|s| (true, s))).chain(ACCEPTED.iter().map(|s| (false, s)));
    let mut files = Vec::new();
    let mut expected = Vec::new();
    for (i, (refused, snippet)) in snippets.enumerate() {
        let file = dir.join(format!("case_{i}.dart"));
        let prefixed = if snippet.contains("p.") {
            "import 'first.dart' as p;\nimport 'second.dart' as p;\n"
        } else {
            ""
        };
        let source = format!(
            "import 'first.dart';\nimport 'second.dart' hide Error;\n{prefixed}{snippet}\nvoid main() {{}}\n"
        );
        std::fs::write(&file, source).unwrap();
        expected.push((file.to_string_lossy().into_owned(), refused, snippet));
        files.push(file);
    }
    let found = errors(&files, true);
    for (file, refused, snippet) in expected {
        let ours: Vec<&CompileError> = found.iter().filter(|e| e.file == file).collect();
        let headlines: Vec<String> = ours.iter().map(|e| e.headline()).collect();
        assert_eq!(!ours.is_empty(), refused, "{snippet}: {headlines:#?}");
        if refused {
            assert!(
                headlines
                    .iter()
                    .any(|h| h.contains("is defined in the libraries") || h.contains("ambiguous")),
                "{snippet}: {headlines:#?}"
            );
        }
    }
}

#[test]
fn ambiguous_names_are_errors_where_they_are_used() {
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(ambiguous_names)
        .unwrap()
        .join()
        .unwrap();
}
