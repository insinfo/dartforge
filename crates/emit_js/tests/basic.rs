//! Differential test: each `programs/*.dart` is compiled by DartForge, run on
//! Node and compared with `dart run` of the same file.

use std::path::{Path, PathBuf};
use std::process::Command;

fn programs_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs")
}

fn dart_run(file: &Path) -> String {
    let out = Command::new("dart")
        .arg("run")
        .arg("--enable-asserts")
        .arg(file)
        .output()
        .expect("dart on PATH");
    assert!(
        out.status.success(),
        "dart run failed on {}: {}",
        file.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")
}

fn compile_and_run(file: &Path) -> String {
    let name = file.file_stem().unwrap().to_string_lossy().to_string();
    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/emit_js_tests")
        .join(&name);
    let _ = std::fs::remove_dir_all(&out_dir);
    let emitted = dartforge_emit_js::compile(file, None, None).expect("compilation");
    dartforge_emit_js::write(
        &emitted,
        &out_dir,
        &dartforge_emit_js::default_dart_sdk_js(),
    )
    .expect("write");
    let out = Command::new("node")
        .arg(out_dir.join("main.mjs"))
        .output()
        .expect("node on PATH");
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    if !out.status.success() {
        panic!(
            "node failed on {}:\n--- stdout ---\n{stdout}\n--- stderr ---\n{}",
            name,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    stdout
}

fn check(name: &str) {
    let file = programs_dir().join(format!("{name}.dart"));
    let expected = dart_run(&file);
    let actual = compile_and_run(&file);
    if expected != actual {
        let e: Vec<&str> = expected.lines().collect();
        let o: Vec<&str> = actual.lines().collect();
        let mut diff = String::new();
        for i in 0..e.len().max(o.len()) {
            let a = e.get(i).copied().unwrap_or("<end>");
            let b = o.get(i).copied().unwrap_or("<end>");
            if a != b {
                diff.push_str(&format!("line {}: dart=`{a}` node=`{b}`\n", i + 1));
            }
        }
        panic!("output diverges in {name}:\n{diff}");
    }
}

#[test]
fn p1_basic() {
    check("p1_basic");
}
#[test]
fn p2_functions() {
    check("p2_functions");
}
#[test]
fn p3_classes() {
    check("p3_classes");
}
#[test]
fn p4_collections() {
    check("p4_collections");
}
#[test]
fn p5_exceptions() {
    check("p5_exceptions");
}
#[test]
fn p6_async() {
    check("p6_async");
}
#[test]
fn async_state_machine() {
    check("async_state_machine");
}
/// The zone refuses what delivers the result of an `async` or `async*` function.
#[test]
fn errors_of_an_async_end() {
    check("errors_of_an_async_end");
}
/// A `null` that an `async` function cannot give is the error of its future.
#[test]
fn null_from_an_async_function() {
    check("null_from_an_async_function");
}
/// The end of the stack inside an `async` function goes to the caller.
#[test]
fn overflow_of_an_async_function() {
    check("overflow_of_an_async_function");
}
#[test]
fn main_arguments() {
    check("main_arguments");
    check("main_arguments_message");
}
#[test]
fn p7_dynamic() {
    check("p7_dynamic");
}
#[test]
fn generic_literal_in_a_context() {
    check("generic_literal_in_a_context");
}
#[test]
fn literal_in_a_promoted_context() {
    check("literal_in_a_promoted_context");
}
#[test]
fn dynamic_index_through_an_interface() {
    check("dynamic_index_through_an_interface");
}
#[test]
fn dynamic_case_of_a_switch() {
    check("dynamic_case_of_a_switch");
}
#[test]
fn call_of_a_function_local() {
    check("call_of_a_function_local");
}

#[test]
fn called_getter_checks() {
    check("called_getter_checks");
}

#[test]
fn promoted_callee_check() {
    check("promoted_callee_check");
}
#[test]
fn p7_patterns() {
    check("p7_patterns");
}
#[test]
fn p7_libraries() {
    check("p7_libraries/main");
}
#[test]
fn p3_generics() {
    check("p3_generics");
}
#[test]
fn p8_nosuchmethod_order() {
    check("p8_nosuchmethod_order");
}

/// Identifier resolved through the lexical scope (the resolution of the shared
/// inference): the top-level declaration wins over the inherited member with the
/// same name.
#[test]
fn p9_lexical_scope() {
    check("p9_lexical_scope");
}

/// Reified type arguments coming from the shared inference: instantiation of
/// generic calls, collection literals, constructors and closures, observed
/// through `is`, `as`, `runtimeType` and the printed `T`
/// (docs/INFERENCIA-JS-ALINHAMENTO.md §4). Previously, 12 lines diverged from the VM.
#[test]
fn p10_reified_types() {
    check("p10_reified_types");
}

#[test]
fn indexed_assignment_order() {
    check("index_assignment_order");
}

#[test]
fn property_assignment_order() {
    check("property_assignment_order");
}

/// A dynamic call of a private name shows the Dart name in the
/// `NoSuchMethodError` and in `Invocation.memberName`.
#[test]
fn private_dynamic_names() {
    check("private_dynamic_names");
}

#[test]
fn private_symbols() {
    check("private_symbols");
}

/// Printed function types as on the VM: the type parameters of generic
/// function types are `Y0`, `F1Y0`… (DDC's runtime prints `T1`, corrected in
/// the copied `dart_sdk.js`, `patch_dart_sdk`) and named parameters keep
/// their source names.
#[test]
fn function_type_names() {
    check("function_type_names");
}

/// `super.m` gives the superclass to `dart.bind`, which reads the type there (JS392): in
/// the runtime of development, and in the one that `--sdk-ddc` takes as it is.
#[test]
fn bind_takes_the_class_of_super() {
    let text = std::fs::read_to_string(dartforge_emit_js::default_dart_sdk_js()).unwrap();
    for patched in [
        dartforge_emit_js::patch_dart_sdk(&text),
        dartforge_emit_js::patch_what_the_code_needs(&text),
    ] {
        assert!(patched.contains("function bind(obj, name, method, providedType, holder) {"));
        assert!(!patched.contains("function bind(obj, name, method) {"));
    }
}

/// `WeakReference` and `Finalizer` with the `WeakRef` and `FinalizationRegistry`
/// of JavaScript and without them (Firefox 78, Safari 11), deleted before any
/// module is loaded: dart2js answers the same in both.
#[test]
fn weak_references_without_javascript_support() {
    check("weak_references");
    let out_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/emit_js_tests/weak_references");
    // Node's own `fetch` builds a `FinalizationRegistry` when first used.
    let preload = out_dir.join("without_weak_references.cjs");
    std::fs::write(
        &preload,
        "void globalThis.Response;\ndelete globalThis.WeakRef;\ndelete globalThis.FinalizationRegistry;\n",
    )
    .unwrap();
    let out = Command::new("node")
        .arg("--require")
        .arg(&preload)
        .arg(out_dir.join("main.mjs"))
        .output()
        .expect("node on PATH");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        dart_run(&programs_dir().join("weak_references.dart"))
    );
}

#[test]
fn extension_resolution() {
    check("extension_resolution");
}

#[test]
fn extension_patterns_read_once() {
    check("extension_patterns_read_once");
}

/// Every identifier of `text`, outside its strings.
fn identifiers(text: &str) -> std::collections::BTreeSet<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut quote = None;
    let mut word = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if quote.is_none() && (c.is_ascii_alphanumeric() || c == '_' || c == '$') {
            word.push(c);
            continue;
        }
        if !word.starts_with(|c: char| c.is_ascii_digit()) && !word.is_empty() {
            names.insert(word.clone());
        }
        word.clear();
        match quote {
            Some(_) if c == '\\' => _ = chars.next(),
            Some(q) if c == q => quote = None,
            None if matches!(c, '"' | '`') => quote = Some(c),
            _ => {}
        }
    }
    names
}

/// The program of `tests/programs/names_of_the_emitter.dart` again, with locals and
/// parameters named like everything that its own module names: temporaries,
/// aliases, helpers, properties. It gives the same output, each function adding
/// the locals that it declares.
#[test]
fn locals_named_like_the_names_of_the_emitter() {
    const RESERVED: &str = "assert await break case catch class const continue default do else \
        enum extends false final finally for if in is new null rethrow return super switch this \
        throw true try var void while with yield";
    let template = programs_dir().join("names_of_the_emitter.dart");
    let source = std::fs::read_to_string(&template).unwrap();
    let emitted = dartforge_emit_js::compile(&template, None, None).expect("compilation");
    let used = identifiers(&source);
    let mut names = std::collections::BTreeSet::new();
    for (_, text) in &emitted.modules {
        names.extend(identifiers(text));
    }
    // Those of other programs, of the production profile and of its numbering.
    for prefix in [
        "t$", "t$l", "t$w", "t$e", "t$ex", "t$st", "t$c", "t$m", "T$", "x$s", "L$s",
    ] {
        names.extend((0..12).map(|n| format!("{prefix}{n}")));
    }
    let others = "t$R t$M t$P t$C t$G t$O t$Q t$T0 t$constRecord t$constTearOff t$constInstance \
        K1$0123456789ab $this $__dfp $add $_get $_set $plus args a opts self";
    names.extend(others.split_whitespace().map(str::to_string));
    names.retain(|n| !used.contains(n) && !RESERVED.split_whitespace().any(|r| r == n));
    assert!(names.contains("t$0") && names.contains("opts") && names.contains("$length"));
    let names: Vec<String> = names.into_iter().collect();
    let out = std::env::temp_dir().join(format!("dartforge-names-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    // Each name is a parameter in one of the programs and a local in the other.
    for turn in 0..2 {
        // A named parameter cannot be private.
        let parameter = |i: usize| i % 2 == turn && !names[i].starts_with('_');
        let (mut parameters, mut locals, mut all) = (String::new(), String::new(), String::new());
        for (i, n) in names.iter().enumerate() {
            if parameter(i) {
                parameters += &format!("int {n} = {i}, ");
            } else {
                locals += &format!("final {n} = {i};\n");
            }
            all += &format!("final {n} = {i};\n");
        }
        let sum: String = names.iter().map(|n| format!(" + {n}")).collect();
        let text = source
            .replace("/*parameters*/", &format!(", {{{parameters}}}"))
            .replacen("/*locals*/", &locals, 1)
            .replace("/*locals*/", &all)
            .replace("/*sum*/", &sum);
        let file = out.join(format!("names_{turn}.dart"));
        std::fs::write(&file, text).unwrap();
        assert_eq!(
            compile_and_run(&file),
            dart_run(&file),
            "{}",
            file.display()
        );
    }
    std::fs::remove_dir_all(&out).unwrap();
}
