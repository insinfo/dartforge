//! The programs the JS compilers refuse are the ones the CFE refuses.
//!
//! `rejection/cfe_3_6_2.txt` has programs with the verdict the official compiler
//! gave them. The ones it accepts must pass with no error, which matters more
//! than the rest: they are the programs an analyzer-like checker would refuse.
//! What comes after a line `// lib.dart` is the library `lib.dart` of the program.
//!
//! The verdicts of `rejection/specification.txt` are those of the language
//! specification and of `dart analyze`; those of `rejection/interop_3_6_2.txt`,
//! with the messages, are those of dart2js; those of `rejection/vm_3_6_2.txt` are
//! the CFE's for a native target.
//!
//! `rejection/cfe_3_14_5.txt` has the verdicts that change with the libraries of
//! 3.14.5 (`DARTFORGE_SDK_LIB_3_14`), the front end that goes with them, and
//! `rejection/interop_3_14_5.txt` those of the interop rules.
//! `rejection/newer_syntax_3_14_5.txt` has the programs whose syntax 3.6.2 does not have.

use dartforge_elements::environment::{CompilationEnvironment, EnvironmentTarget};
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
fn errors(files: &[PathBuf], sdk_lib: &Path, web: bool) -> Vec<CompileError> {
    errors_and_warnings(files, sdk_lib, web, None).0
}

/// [`errors`] with the packages of a `package_config.json`, and the warnings.
fn errors_and_warnings(
    files: &[PathBuf],
    sdk_lib: &Path,
    web: bool,
    packages: Option<&Path>,
) -> (Vec<CompileError>, Vec<String>) {
    let (errors, warnings, _) = checked(files, sdk_lib, web, packages);
    (errors, warnings)
}

/// [`errors_and_warnings`], and how many warnings of types there are besides, which are
/// printed.
fn checked(
    files: &[PathBuf],
    sdk_lib: &Path,
    web: bool,
    packages: Option<&Path>,
) -> (Vec<CompileError>, Vec<String>, usize) {
    let mut sdk = SdkLayout::load(sdk_lib, "dartdevc").unwrap();
    // As in every compilation: without it a query of the environment is not known.
    let target = if web {
        EnvironmentTarget::JavaScript
    } else {
        EnvironmentTarget::NativeAot
    };
    let environment = CompilationEnvironment::new(target, &sdk, false, &[]).unwrap();
    environment.install(&mut sdk);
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
    let (outline, bodies) = warnings.print(&program);
    let of_the_checks = warnings.of_the_checks(&program).collect();
    (found, of_the_checks, outline + bodies)
}

/// The cases of a file: the verdict and the source.
fn cases(text: &str) -> Vec<(&str, &str)> {
    (text.split("\n=== ").skip(1))
        .map(|case| case.split_once('\n').unwrap())
        .collect()
}

/// Checks the verdicts of `text` with the library `sdk_lib`; those of `changed`
/// take the place of the ones of 3.6.2.
fn check(text: &str, sdk_lib: &Path, changed: &str) -> usize {
    check_for(text, sdk_lib, changed, true)
}

/// [`check`] against the compiler for the web, or for a native target.
fn check_for(text: &str, sdk_lib: &Path, changed: &str, web: bool) -> usize {
    let changed = cases(changed);
    let mut used = vec![0; changed.len()];
    // Without the messages.
    let program = |case: &str| -> String {
        let lines = case.trim_end().lines();
        lines
            .filter(|l| !l.starts_with("//! "))
            .map(|l| format!("{l}\n"))
            .collect()
    };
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
    for (i, (verdict, source)) in cases(text).into_iter().enumerate() {
        let new = changed.iter().position(|(_, s)| {
            let s = s.trim_end();
            // The long programs, by their beginning: the accepted one of the
            // pair, since the refused one keeps its verdict.
            s.strip_suffix("\n...")
                .map_or(program(source) == program(s), |start| {
                    verdict == "accepted" && source.starts_with(start)
                })
        });
        let (verdict, source) = new.map_or((verdict, source), |n| {
            used[n] += 1;
            let (verdict, same) = changed[n];
            // The messages too, unless the rest of the program is left out.
            (
                verdict,
                if same.trim_end().ends_with("\n...") {
                    source
                } else {
                    same
                },
            )
        });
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
    assert!(
        used.iter().all(|&n| n == 1),
        "changed cases found: {used:?}"
    );
    let (errors, warnings) = errors_and_warnings(&files, sdk_lib, web, Some(&packages));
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

const CFE_3_6_2: &str = include_str!("rejection/cfe_3_6_2.txt");

/// The library of the SDK of the environment.
fn default_sdk() -> PathBuf {
    SdkLayout::discover().expect("an SDK")
}

#[test]
fn the_verdicts_on_a_native_target_are_the_cfes() {
    let text = include_str!("rejection/vm_3_6_2.txt");
    let cases = with_a_large_stack(move || check_for(text, &default_sdk(), "", false));
    assert!(cases > 40, "only {cases} cases");
}

#[test]
fn the_rules_of_interop_are_those_of_dart2js() {
    let text = include_str!("rejection/interop_3_6_2.txt");
    let cases = with_a_large_stack(move || check(text, &default_sdk(), ""));
    assert!(cases > 380, "only {cases} cases");
}

fn with_a_large_stack<T: Send + 'static>(test: impl FnOnce() -> T + Send + 'static) -> T {
    // The inference of the batch recurses more than a test thread's stack holds.
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn what_the_specification_forbids_is_refused() {
    let text = include_str!("rejection/specification.txt");
    assert!(with_a_large_stack(move || check(text, &default_sdk(), "")) >= 6);
}

#[test]
fn the_verdicts_on_newer_syntax_are_the_cfes() {
    let text = include_str!("rejection/newer_syntax_3_14_5.txt");
    assert!(with_a_large_stack(move || check(text, &default_sdk(), "")) >= 8);
}

/// What a dot shorthand reads and what a mixin application creates are constants in a
/// local one too, without a warning.
#[test]
fn a_valid_local_constant_has_no_warning() {
    let dir = tempfile::tempdir().unwrap();
    let main = dir.path().join("main.dart");
    std::fs::write(
        &main,
        "enum E { x, y }
         class C { const C(); const C.n(); static int m() => 1; static const k = 1; }
         extension type const X(int i) {}
         mixin M {}
         class D = C with M;
         void main() {
           const a = [E.x == .values, E.x == .y, C() == .m, C() == .new, C() == .n, C() == .k];
           const b = E.x == .values, c = D() == .new, d = X(1) == .new, e = X.new;
           const f = D(), g = D.n(), h = D.new();
           print([a, b, c, d, e, f, g, h]);
         }",
    )
    .unwrap();
    let (errors, _, warnings) = with_a_large_stack(move || {
        checked(std::slice::from_ref(&main), &default_sdk(), true, None)
    });
    assert!(errors.is_empty(), "{errors:#?}");
    assert_eq!(warnings, 0);
}

/// A constant has no limit of size: each program is one that the official compilers of both
/// versions accept, and the refused one of each pair fails only in its last link.
#[test]
fn a_long_constant_is_evaluated_to_its_end() {
    let many = |n: usize, part: &dyn Fn(usize) -> String, between: &str| {
        (0..n).map(part).collect::<Vec<_>>().join(between)
    };
    let chain = |operand: &str, op: &str| many(1000, &|_| operand.to_string(), op);
    let conditions = many(1000, &|i| format!("n == {} ? {i}", i + 1), " : ");
    let variables = many(300, &|i| format!("const c{i} = c{} + 1;\n", i + 1), "");
    let fields = many(
        300,
        &|i| format!("static const c{i} = c{} + 1;\n", i + 1),
        "",
    );
    let redirecting = many(
        100,
        &|i| format!("const C.c{}(int v) : this.c{i}(v + 1);\n", i + 1),
        "",
    );
    let created = format!(
        "class C {{\nconst C.c0(this.v) : assert(v <= 100);\n{redirecting}final int v;\n}}\n"
    );
    let parentheses = format!("{}n{}", "(".repeat(300), " && n)".repeat(300));
    let classes = many(
        150,
        &|i| format!("class C{} extends C{i} {{ const C{0}(); }}\n", i + 1),
        "",
    );
    let equality = "class C0 { const C0(); bool operator ==(Object o) => true; }";
    let programs = [
        (
            format!("const n = true; const c = {parentheses} && "),
            "n",
            "1 ~/ 0 == 0",
        ),
        (
            format!("{equality}\n{classes}const c = "),
            "[C150()]",
            "{C150()}",
        ),
        (
            format!("const n = 0; const c = {} + ", chain("n", " + ")),
            "0",
            "1 ~/ 0",
        ),
        (
            format!("const n = true; const c = {} && ", chain("n", " && ")),
            "n",
            "1 ~/ 0 == 0",
        ),
        (
            format!("const n = false; const c = {} || ", chain("n", " || ")),
            "n",
            "1 ~/ 0 == 0",
        ),
        (
            format!("const int? n = null; const c = {} ?? ", chain("n", " ?? ")),
            "0",
            "1 ~/ 0",
        ),
        (
            format!("const n = 'a'; const c = {} + ", chain("n", " + ")),
            "n",
            "(0 as String)",
        ),
        (
            format!("const n = 0; const c = {conditions} : "),
            "n",
            "1 ~/ 0",
        ),
        (format!("{variables}const c300 = "), "0", "1 ~/ 0"),
        (format!("{created}const c = C.c100("), "0)", "1)"),
    ];
    let mut text = String::from("\n");
    for (start, good, bad) in &programs {
        for (verdict, end) in [("accepted", good), ("refused", bad)] {
            text += &format!("=== {verdict}\n{start}{end};\nvoid main() {{}}\n");
        }
    }
    for (verdict, end) in [("accepted", "0"), ("refused", "1 ~/ 0")] {
        text += &format!(
            "=== {verdict}\nclass S {{\n{fields}static const c300 = {end};\n}}\nvoid main() {{}}\n"
        );
    }
    let cases = with_a_large_stack(move || check(&text, &default_sdk(), ""));
    assert_eq!(cases, 2 * (programs.len() + 1));
}

#[test]
fn the_verdicts_are_the_cfes() {
    let cases = with_a_large_stack(|| check(CFE_3_6_2, &default_sdk(), ""));
    assert!(cases > 400, "only {cases} cases");
}

#[test]
fn the_verdicts_of_3_14_are_the_cfes() {
    let Some(lib) = std::env::var_os("DARTFORGE_SDK_LIB_3_14") else {
        eprintln!("DARTFORGE_SDK_LIB_3_14 not set; test skipped");
        return;
    };
    let changed = include_str!("rejection/cfe_3_14_5.txt");
    with_a_large_stack(move || check(CFE_3_6_2, Path::new(&lib), changed));
}

#[test]
fn the_rules_of_interop_of_3_14_are_those_of_dart2js() {
    let Some(lib) = std::env::var_os("DARTFORGE_SDK_LIB_3_14") else {
        eprintln!("DARTFORGE_SDK_LIB_3_14 not set; test skipped");
        return;
    };
    let text = include_str!("rejection/interop_3_6_2.txt");
    let changed = include_str!("rejection/interop_3_14_5.txt");
    with_a_large_stack(move || check(text, Path::new(&lib), changed));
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
        let found = errors(std::slice::from_ref(&main), &default_sdk(), web);
        assert!(found.is_empty(), "{found:?}");
    }
}

/// The lines of `rejection/sound_flow.dart` that the CFE of 3.14.5 refuses in the
/// language version `version`.
fn refused_with_sound_flow(text: &str, version: &str) -> Vec<usize> {
    (text.lines().enumerate())
        .filter(|(_, line)| {
            line.rsplit_once(" // ")
                .is_some_and(|(_, versions)| versions.split(' ').any(|v| v == version))
        })
        .map(|(i, _)| i + 1)
        .collect()
}

/// From the language version 3.9 on a test that the types decide has one way out.
/// Each line of the program is a function, and has the versions that refuse it.
#[test]
fn sound_flow_analysis_follows_the_language_version() {
    with_a_large_stack(|| {
        let text = include_str!("rejection/sound_flow.dart");
        let dir = tempfile::tempdir().unwrap();
        for (version, cases) in [("3.9", 59), ("3.8", 182)] {
            let main = dir.path().join(format!("main_{}.dart", &version[2..]));
            let marker = format!("// @dart={version}\n");
            std::fs::write(&main, text.replacen("// @dart=3.9\n", &marker, 1)).unwrap();
            let refused = refused_with_sound_flow(text, version);
            assert_eq!(refused.len(), cases);
            let found = errors(&[main], &default_sdk(), true);
            let mut lines: Vec<usize> = found.iter().map(|e| e.line).collect();
            lines.sort_unstable();
            lines.dedup();
            let source = |lines: &[usize], of: &[usize]| -> Vec<String> {
                (lines.iter().filter(|l| !of.contains(l)))
                    .map(|&l| format!("{l}: {}", text.lines().nth(l - 1).unwrap_or_default()))
                    .collect()
            };
            assert!(
                lines == refused,
                "{version}\nrefused only here: {:#?}\naccepted only here: {:#?}",
                source(&lines, &refused),
                source(&refused, &lines)
            );
        }
    });
}

/// Before Dart 3.7 a null check of a property starts from its declared type, and
/// drops what an `is` had promoted it to (dart-lang/sdk#56893). The verdicts are
/// those of the CFE 3.6.2.
#[test]
fn a_null_check_of_a_promoted_property_follows_the_version() {
    const PROGRAM: &str = "class C { final Object? _o; C(this._o); }\n\
        int a(C c) { if (c._o is Null) { if (c._o == null) return 1; } else { return 2; } }\n\
        int b(C c) { if (c._o is int) { c._o.isEven; if (c._o != null) return c._o.abs(); } return 1; }\n\
        int d(C c) { if (c._o is int) { c._o!; return c._o.abs(); } return 1; }\n\
        int e(C c) { if (c._o is int?) { c._o!; return c._o.abs(); } return 1; }\n\
        int f(C c) { if (c._o is int?) { c._o ?? (throw 1); return c._o.abs(); } return 1; }\n\
        void main() {}\n";
    let dir = tempfile::tempdir().unwrap();
    for (version, refused) in [("3.6", vec![3, 4, 5, 6, 7]), ("3.7", vec![])] {
        let main = dir.path().join(format!("main_{}.dart", &version[2..]));
        std::fs::write(&main, format!("// @dart={version}\n{PROGRAM}")).unwrap();
        let found = errors(&[main], &default_sdk(), true);
        let mut lines: Vec<usize> = found.iter().map(|e| e.line).collect();
        lines.sort_unstable();
        lines.dedup();
        assert_eq!(lines, refused, "{version}");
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
        let found = errors(&[main], &default_sdk(), true);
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
    let found = errors(&files, &default_sdk(), true);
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
