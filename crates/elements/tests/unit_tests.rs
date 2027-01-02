use dartforge_elements::load::load;
use dartforge_elements::model::*;
use dartforge_elements::sdk::SdkLayout;
use dartforge_intern::{Interner, SymbolId};
use std::fs;
use std::path::Path;
use tempfile::tempdir;

fn empty_sdk(dir: &Path) -> SdkLayout {
    let lib_dir = dir.join("lib");
    fs::create_dir_all(&lib_dir).unwrap();
    let libraries_json = lib_dir.join("libraries.json");
    fs::write(
        &libraries_json,
        r#"{
            "dartdevc": {
                "libraries": {
                    "core": {
                        "uri": "core/core.dart",
                        "patches": []
                    }
                }
            }
        }"#,
    )
    .unwrap();

    let core_dir = lib_dir.join("core");
    fs::create_dir_all(&core_dir).unwrap();
    fs::write(
        core_dir.join("core.dart"),
        "library dart.core; class Object {} class int extends Object {} class String extends Object {} class bool extends Object {}",
    )
    .unwrap();

    SdkLayout::load(&lib_dir, "dartdevc").expect("loads a fake sdk layout")
}

#[test]
fn test_part_and_part_of() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let main_dart = proj_dir.join("main.dart");
    let part_dart = proj_dir.join("foo.dart");

    fs::write(
        &main_dart,
        r#"
        library my_lib;
        part 'foo.dart';
        class MainClass {}
        "#,
    )
    .unwrap();

    fs::write(
        &part_dart,
        r#"
        part of my_lib;
        class PartClass {}
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loading failed");

    assert!(prog.libraries.len() >= 2); // dart:core e my_lib
    let my_lib = prog
        .libraries
        .iter()
        .find(|l| l.uri.contains("main.dart"))
        .expect("encontra my_lib");

    assert_eq!(my_lib.units.len(), 2);
    let u0 = &prog.units[my_lib.units[0].0 as usize];
    let u1 = &prog.units[my_lib.units[1].0 as usize];

    assert_eq!(u0.role, UnitRole::Library);
    assert_eq!(u1.role, UnitRole::Part);

    let main_sym = interner.intern("MainClass");
    let part_sym = interner.intern("PartClass");

    assert!(my_lib.declared.contains_key(&main_sym));
    assert!(my_lib.declared.contains_key(&part_sym));
}

#[test]
fn test_prefixes() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let main_dart = proj_dir.join("main.dart");
    let lib_b_dart = proj_dir.join("lib_b.dart");

    fs::write(
        &main_dart,
        r#"
        import 'lib_b.dart' as p;
        class A {}
        "#,
    )
    .unwrap();

    fs::write(
        &lib_b_dart,
        r#"
        class B {}
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loading failed");
    let my_lib = prog
        .libraries
        .iter()
        .find(|l| l.uri.contains("main.dart"))
        .unwrap();

    let p_sym = interner.intern("p");
    let b_sym = interner.intern("B");

    // B must not be in the root scope without a prefix
    assert!(!my_lib.scope.contains_key(&b_sym));

    // B must be in prefix p
    assert!(my_lib.prefixes.contains_key(&p_sym));
    let pref_ns = &my_lib.prefixes[&p_sym];
    assert!(pref_ns.contains_key(&b_sym));
}

#[test]
fn test_show_hide_sequence() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let main_dart = proj_dir.join("main.dart");
    let lib_b_dart = proj_dir.join("lib_b.dart");

    // Exports with show followed by hide
    fs::write(
        &main_dart,
        r#"
        export 'lib_b.dart' show a, b hide b;
        "#,
    )
    .unwrap();

    fs::write(
        &lib_b_dart,
        r#"
        class a {}
        class b {}
        class c {}
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loading failed");
    let my_lib = prog
        .libraries
        .iter()
        .find(|l| l.uri.contains("main.dart"))
        .unwrap();

    let a_sym = interner.intern("a");
    let b_sym = interner.intern("b");
    let c_sym = interner.intern("c");

    assert!(my_lib.exported.contains_key(&a_sym));
    assert!(!my_lib.exported.contains_key(&b_sym));
    assert!(!my_lib.exported.contains_key(&c_sym));
}

#[test]
fn test_cyclic_reexports() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let a_dart = proj_dir.join("a.dart");
    let b_dart = proj_dir.join("b.dart");

    fs::write(
        &a_dart,
        r#"
        export 'b.dart';
        class FromA {}
        "#,
    )
    .unwrap();

    fs::write(
        &b_dart,
        r#"
        export 'a.dart';
        class FromB {}
        "#,
    )
    .unwrap();

    let prog = load(&a_dart, &sdk, None, &mut interner).expect("must resolve cyclic reexports");

    let lib_a = prog
        .libraries
        .iter()
        .find(|l| l.uri.contains("a.dart"))
        .unwrap();
    let lib_b = prog
        .libraries
        .iter()
        .find(|l| l.uri.contains("b.dart"))
        .unwrap();

    let sym_a = interner.intern("FromA");
    let sym_b = interner.intern("FromB");

    // Both reexport each other and converge at the fixpoint
    assert!(lib_a.exported.contains_key(&sym_a));
    assert!(lib_a.exported.contains_key(&sym_b));

    assert!(lib_b.exported.contains_key(&sym_a));
    assert!(lib_b.exported.contains_key(&sym_b));
}

/// Chains of reexports longer than any fixed number of rounds (FE111): 600
/// libraries in a chain the loader finds from its head, and 600 that the
/// importer lists from the tail, so that whatever the order of the rounds one
/// chain brings its name one library per round.
#[test]
fn test_long_reexport_chains() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();
    const N: usize = 600;
    for i in 0..N {
        fs::write(
            proj_dir.join(format!("a{i}.dart")),
            format!("export 'a{}.dart';\n", i + 1),
        )
        .unwrap();
        fs::write(
            proj_dir.join(format!("b{i}.dart")),
            format!("export 'b{}.dart';\n", i + 1),
        )
        .unwrap();
    }
    fs::write(proj_dir.join(format!("a{N}.dart")), "int fromA() => 1;\n").unwrap();
    fs::write(proj_dir.join(format!("b{N}.dart")), "int fromB() => 2;\n").unwrap();
    let mut main = String::from("import 'a0.dart';\n");
    for i in (0..=N).rev() {
        main.push_str(&format!("import 'b{i}.dart';\n"));
    }
    main.push_str("void main() {}\n");
    let main_dart = proj_dir.join("main.dart");
    fs::write(&main_dart, main).unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loads the chains");
    let lib = |name: &str| {
        prog.libraries
            .iter()
            .find(|l| l.uri.ends_with(&format!("/{name}")))
            .unwrap()
    };
    let from_a = interner.intern("fromA");
    let from_b = interner.intern("fromB");
    assert!(lib("a0.dart").exported.contains_key(&from_a));
    assert!(lib("b0.dart").exported.contains_key(&from_b));
    assert!(lib("main.dart").scope.contains_key(&from_a));
    assert!(lib("main.dart").scope.contains_key(&from_b));
}

#[test]
fn test_local_shadowing() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let main_dart = proj_dir.join("main.dart");
    let helper_dart = proj_dir.join("helper.dart");

    fs::write(
        &main_dart,
        r#"
        import 'helper.dart';
        class Foo {}
        "#,
    )
    .unwrap();

    fs::write(
        &helper_dart,
        r#"
        class Foo {}
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loading failed");
    let my_lib = prog
        .libraries
        .iter()
        .find(|l| l.uri.contains("main.dart"))
        .unwrap();

    let foo_sym = interner.intern("Foo");
    let binding = my_lib.scope.get(&foo_sym).expect("Foo must be in scope");

    // A local declaration shadows the import: not ambiguous!
    assert!(!binding.ambiguous);
    let local_foo = my_lib.declared[&foo_sym].getter;
    assert_eq!(binding.getter, local_foo);
}

#[test]
fn test_ambiguous_imports() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let main_dart = proj_dir.join("main.dart");
    let lib_1 = proj_dir.join("lib1.dart");
    let lib_2 = proj_dir.join("lib2.dart");

    fs::write(
        &main_dart,
        r#"
        import 'lib1.dart';
        import 'lib2.dart';
        "#,
    )
    .unwrap();

    fs::write(
        &lib_1,
        r#"
        class Conflict {}
        "#,
    )
    .unwrap();

    fs::write(
        &lib_2,
        r#"
        class Conflict {}
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loading failed");
    let my_lib = prog
        .libraries
        .iter()
        .find(|l| l.uri.contains("main.dart"))
        .unwrap();

    let conflict_sym = interner.intern("Conflict");
    let binding = my_lib
        .scope
        .get(&conflict_sym)
        .expect("Conflict must be in scope");

    // Must be marked as ambiguous
    assert!(binding.ambiguous);
}

#[test]
fn test_supertype_resolution() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let main_dart = proj_dir.join("main.dart");

    fs::write(
        &main_dart,
        r#"
        class Base {}
        mixin Mix {}
        class Iface {}
        class Sub extends Base with Mix implements Iface {}
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loading failed");

    let sub_sym = interner.intern("Sub");
    let base_sym = interner.intern("Base");
    let mix_sym = interner.intern("Mix");
    let iface_sym = interner.intern("Iface");

    let sub_class = prog.classes.iter().find(|c| c.name == sub_sym).unwrap();

    let base_id = ClassId(
        prog.classes
            .iter()
            .position(|c| c.name == base_sym)
            .unwrap() as u32,
    );
    let mix_id = ClassId(prog.classes.iter().position(|c| c.name == mix_sym).unwrap() as u32);
    let iface_id = ClassId(
        prog.classes
            .iter()
            .position(|c| c.name == iface_sym)
            .unwrap() as u32,
    );

    assert_eq!(sub_class.supertype_class, Some(base_id));
    assert_eq!(sub_class.mixin_classes, vec![mix_id]);
    assert_eq!(sub_class.interface_classes, vec![iface_id]);
}

/// Without `extends`, the superclass is the `Object` of `dart:core`, also when
/// the library declares a class with that name.
#[test]
fn the_default_superclass_is_not_looked_up_by_name() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();
    let main_dart = tmp.path().join("main.dart");
    fs::write(
        &main_dart,
        r#"
        class Object {}
        class Plain {}
        class Written extends Object {}
        "#,
    )
    .unwrap();

    let prog = load(&main_dart, &sdk, None, &mut interner).expect("loading failed");

    let object_sym = interner.intern("Object");
    let class = |name: SymbolId, in_core: bool| {
        prog.classes
            .iter()
            .position(|c| c.name == name && (Some(c.library) == prog.core) == in_core)
            .map(|i| ClassId(i as u32))
            .unwrap()
    };
    let core_object = class(object_sym, true);
    let own_object = class(object_sym, false);
    let plain = class(interner.intern("Plain"), false);
    let written = class(interner.intern("Written"), false);

    assert_eq!(prog.class(core_object).supertype_class, None);
    assert_eq!(prog.class(own_object).supertype_class, Some(core_object));
    assert_eq!(prog.class(plain).supertype_class, Some(core_object));
    assert_eq!(prog.class(written).supertype_class, Some(own_object));
}

#[test]
fn test_supertype_through_alias_parameters() {
    // A type parameter of an alias takes the argument written for it, never a
    // class of the same name; nesting that doubles at each level costs once
    // per alias; a long chain has no limit; a cycle gives no class.
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();
    let main_dart = proj_dir.join("main.dart");
    let nested: String = (1..=30)
        .map(|i| format!("typedef D{i}<X> = D{p}<D{p}<X>>;\n", p = i - 1))
        .collect();
    let chain: String = (1..100)
        .map(|i| format!("typedef L{i} = L{};\n", i - 1))
        .collect();
    fs::write(
        &main_dart,
        format!(
            "class T {{}}\n\
             class Base {{}}\n\
             mixin Mix {{}}\n\
             typedef Id<T> = T;\n\
             typedef A = Id<Id<Base>>;\n\
             typedef W = Id<Mix>;\n\
             class C1 extends A with W {{}}\n\
             typedef D0<X> = X;\n\
             {nested}\
             typedef AD = D30<Base>;\n\
             class C2 extends AD {{}}\n\
             typedef L0 = Base;\n\
             {chain}\
             class C3 extends L99 {{}}\n\
             typedef Cy = Id<Cy>;\n\
             class C4 extends Cy {{}}\n"
        ),
    )
    .unwrap();

    let (prog, _) = dartforge_elements::load::load_lenient(&main_dart, &sdk, None, &mut interner);
    let id = |name: &str| {
        let sym = interner.lookup(name).unwrap();
        ClassId(prog.classes.iter().position(|c| c.name == sym).unwrap() as u32)
    };
    let (base, mix) = (id("Base"), id("Mix"));
    assert_eq!(prog.class(id("C1")).supertype_class, Some(base));
    assert_eq!(prog.class(id("C1")).mixin_classes, vec![mix]);
    assert_eq!(prog.class(id("C2")).supertype_class, Some(base));
    assert_eq!(prog.class(id("C3")).supertype_class, Some(base));
    assert_eq!(prog.class(id("C4")).supertype_class, None);
}

#[test]
fn test_alias_heads_with_wildcards_raw_bounds_and_wrong_arity() {
    // From 3.7 a type parameter `_` binds nothing, and the `_` of the body is
    // the library's class; before, it is the parameter. Bounds that go round
    // through raw aliases, and an alias given too few arguments, give no
    // class (and end).
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();
    let main_dart = proj_dir.join("main.dart");
    fs::write(
        proj_dir.join("old.dart"),
        "// @dart=3.6\n\
         class Old {}\n\
         typedef Pick<_> = _;\n\
         typedef A = Pick<Old>;\n\
         class V extends A {}\n",
    )
    .unwrap();
    fs::write(
        &main_dart,
        "// @dart=3.7\n\
         import 'old.dart' as old;\n\
         class _ {}\n\
         class Other {}\n\
         class Base {}\n\
         typedef Pick<_> = _;\n\
         typedef A = Pick<Other>;\n\
         class W extends A {}\n\
         typedef Loop<T extends Loop> = T;\n\
         typedef B = Loop;\n\
         class L extends B {}\n\
         typedef L1<T extends L2> = T;\n\
         typedef L2<T extends L1> = T;\n\
         typedef B2 = L1;\n\
         class M extends B2 {}\n\
         typedef First<X, Y> = X;\n\
         typedef F = First<Base>;\n\
         class N extends F {}\n\
         void main() {}\n",
    )
    .unwrap();

    let (prog, _) = dartforge_elements::load::load_lenient(&main_dart, &sdk, None, &mut interner);
    let id = |name: &str| {
        let sym = interner.lookup(name).unwrap();
        ClassId(prog.classes.iter().position(|c| c.name == sym).unwrap() as u32)
    };
    assert_eq!(prog.class(id("W")).supertype_class, Some(id("_")));
    assert_eq!(prog.class(id("V")).supertype_class, Some(id("Old")));
    assert_eq!(prog.class(id("L")).supertype_class, None);
    assert_eq!(prog.class(id("M")).supertype_class, None);
    assert_eq!(prog.class(id("N")).supertype_class, None);
}

#[test]
fn test_inheritance_cycle_detection() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();

    let proj_dir = tmp.path().join("proj");
    fs::create_dir_all(&proj_dir).unwrap();

    let main_dart = proj_dir.join("main.dart");

    fs::write(
        &main_dart,
        r#"
        class A extends B {}
        class B extends A {}
        "#,
    )
    .unwrap();

    let res = load(&main_dart, &sdk, None, &mut interner);
    assert!(res.is_err(), "must fail because of an inheritance cycle");
    let errs = res.err().unwrap();
    assert!(
        errs.iter().any(|e| e.message.contains("inheritance cycle")),
        "expected an inheritance cycle diagnostic, got: {:?}",
        errs
    );
}

/// `build_runner` generated files outside `lib/` (`test/`, `web/`): a
/// relative import of a `.template.dart` that only exists in
/// `.dart_tool/build/generated/<package>/test/` resolves to it, with the URI
/// of the original place, and the generated file's relative imports go back
/// to `test/`. `dart analyze` 3.6.2 gives "No issues found!" on this project
/// (`v01/min/gentest`).
#[test]
fn build_runner_output_outside_lib() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();
    let proj = tmp.path().join("proj");
    fs::create_dir_all(proj.join("test")).unwrap();
    fs::create_dir_all(proj.join("lib")).unwrap();
    fs::create_dir_all(proj.join(".dart_tool/build/generated/gentest/test")).unwrap();
    fs::write(
        proj.join("pubspec.yaml"),
        "name: gentest\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    fs::write(
        proj.join(".dart_tool/package_config.json"),
        r#"{"configVersion":2,"packages":[{"name":"gentest","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    fs::write(
        proj.join("test/x_test.dart"),
        "import 'x_test.template.dart' as ng;\nint f() => ng.valor;\nconst base = 1;\n",
    )
    .unwrap();
    fs::write(
        proj.join(".dart_tool/build/generated/gentest/test/x_test.template.dart"),
        "import 'x_test.dart' as orig;\nconst valor = orig.base + 1;\n",
    )
    .unwrap();
    let entry_path = proj.join("test/x_test.dart");
    let config = proj.join(".dart_tool/package_config.json");
    let prog = load(&entry_path, &sdk, Some(&config), &mut interner).expect("loading failed");
    let generated = prog
        .libraries
        .iter()
        .find(|l| l.uri.ends_with("test/x_test.template.dart"))
        .expect("generated library");
    assert!(generated.uri.starts_with("file://"), "{}", generated.uri);
    let unit = &prog.units[generated.units[0].0 as usize];
    let path = unit
        .path
        .as_ref()
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    assert!(
        path.contains(".dart_tool/build/generated/gentest/test/x_test.template.dart"),
        "{path}"
    );
    let value = interner.intern("valor");
    assert!(generated.declared.contains_key(&value));
    // The generated file's relative import (`x_test.dart`) is the `test/`
    // library, not a nonexistent file in the generated folder.
    let orig = interner.intern("orig");
    let target = generated
        .imports
        .iter()
        .find(|i| i.prefix == Some(orig))
        .expect("import from the generated file");
    assert!(
        prog.library(target.library)
            .uri
            .ends_with("/proj/test/x_test.dart"),
        "{}",
        prog.library(target.library).uri
    );
}

/// `parts-with-imports`: a part's imports apply in it and in its parts and
/// hide those of the file that included it (bare name and prefix); the
/// library's declarations hide every import. Same result as the 3.13.4 CFE
/// (`corpus/macros/406_partes_imports_313`).
#[test]
fn import_scope_per_unit() {
    let tmp = tempdir().unwrap();
    let mut sdk = empty_sdk(tmp.path());
    sdk.experiments
        .push(dartforge_frontend::features::Feature::EnhancedParts);
    let mut interner = Interner::new();
    let proj = tmp.path().join("proj");
    fs::create_dir_all(&proj).unwrap();
    fs::write(proj.join("a.dart"), "int nome() => 1;\n").unwrap();
    fs::write(proj.join("b.dart"), "int nome() => 2;\nint local() => 2;\n").unwrap();
    fs::write(proj.join("c.dart"), "int nome() => 3;\n").unwrap();
    fs::write(
        proj.join("main.dart"),
        "import 'a.dart';\nimport 'a.dart' as p;\npart 'parte.dart';\nint local() => 0;\n",
    )
    .unwrap();
    fs::write(proj.join("parte.dart"), "part of 'main.dart';\nimport 'b.dart';\nimport 'b.dart' as p;\npart 'neta.dart';\npart 'outra.dart';\n").unwrap();
    fs::write(proj.join("neta.dart"), "part of 'parte.dart';\n").unwrap();
    fs::write(
        proj.join("outra.dart"),
        "part of 'parte.dart';\nimport 'c.dart';\n",
    )
    .unwrap();
    let prog = load(&proj.join("main.dart"), &sdk, None, &mut interner).expect("loading failed");
    let lib = prog
        .libraries
        .iter()
        .position(|l| l.uri.ends_with("/main.dart"))
        .map(|i| LibraryId(i as u32))
        .unwrap();
    let unit = |suffix: &str| {
        *prog
            .library(lib)
            .units
            .iter()
            .find(|u| prog.unit(**u).uri.ends_with(suffix))
            .expect(suffix)
    };
    let from = |u: UnitId, name_: &str| -> String {
        let b = prog
            .lookup_in_unit(u, interner.lookup(name_).unwrap())
            .expect(name_);
        assert!(!b.ambiguous, "{name_}");
        match b.getter {
            Some(Element::Function(f)) => prog
                .library(prog.function(f).library)
                .uri
                .rsplit('/')
                .next()
                .unwrap()
                .to_string(),
            other => format!("{other:?}"),
        }
    };
    let prefixed = |u: UnitId| -> String {
        let (p, n) = (
            interner.lookup("p").unwrap(),
            interner.lookup("nome").unwrap(),
        );
        let b = prog.lookup_prefixed_in_unit(u, p, n).expect("p.nome");
        match b.getter {
            Some(Element::Function(f)) => prog
                .library(prog.function(f).library)
                .uri
                .rsplit('/')
                .next()
                .unwrap()
                .to_string(),
            other => format!("{other:?}"),
        }
    };
    let (m, pa, ne, either) = (
        unit("/main.dart"),
        unit("/parte.dart"),
        unit("/neta.dart"),
        unit("/outra.dart"),
    );
    assert_eq!(
        (
            from(m, "nome"),
            from(pa, "nome"),
            from(ne, "nome"),
            from(either, "nome")
        ),
        (
            "a.dart".into(),
            "b.dart".into(),
            "b.dart".into(),
            "c.dart".into()
        )
    );
    assert_eq!(
        (prefixed(m), prefixed(pa), prefixed(ne), prefixed(either)),
        (
            "a.dart".into(),
            "b.dart".into(),
            "b.dart".into(),
            "b.dart".into()
        )
    );
    // The library's declaration wins over the part's import.
    assert_eq!(from(pa, "local"), "main.dart");
    // Without imports in parts, nothing changes: the library scope applies to
    // all of them.
    let proj2 = tmp.path().join("proj2");
    fs::create_dir_all(&proj2).unwrap();
    fs::write(
        proj2.join("main.dart"),
        "import 'a.dart';\npart 'parte.dart';\n",
    )
    .unwrap();
    fs::write(proj2.join("a.dart"), "int nome() => 1;\n").unwrap();
    fs::write(proj2.join("parte.dart"), "part of 'main.dart';\n").unwrap();
    let prog2 = load(&proj2.join("main.dart"), &sdk, None, &mut interner).expect("loading failed");
    assert!(prog2.libraries.iter().all(|l| l.unit_scopes.is_empty()));
}

/// A `part` of the file itself (the language's `part/self_test.dart`): the
/// load ends, with the unit only once and an error at the directive.
#[test]
fn part_of_itself_does_not_reload() {
    let dir = tempdir().unwrap();
    let sdk = empty_sdk(dir.path());
    let main = dir.path().join("self_test.dart");
    fs::write(&main, "part 'self_test.dart';\nmain() {}\n").unwrap();
    let mut names_ = Interner::new();
    let (p, errors) = dartforge_elements::load::load_lenient(&main, &sdk, None, &mut names_);
    let lib = p.library(p.entry.unwrap());
    assert_eq!(lib.units.len(), 1);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code.unwrap().info().name, "part_of_non_part");
}

/// The CFE refuses a file named by two `part` directives, of one library or
/// of two that have the same name (`part/of_multiple_libs_test.dart`).
#[test]
fn a_file_is_a_part_only_once() {
    let dir = tempdir().unwrap();
    let sdk = empty_sdk(dir.path());
    let file = |name: &str, text: &str| {
        let path = dir.path().join(name);
        fs::write(&path, text).unwrap();
        path
    };
    file("p.dart", "part of l;\nint f() => 1;\n");
    file("other.dart", "library l;\npart 'p.dart';\n");
    let twice = file(
        "twice.dart",
        "library l;\npart 'p.dart';\npart './p.dart';\n",
    );
    let two = file(
        "two.dart",
        "library l;\nimport 'other.dart';\npart 'p.dart';\n",
    );
    let one = file("one.dart", "library l;\npart 'p.dart';\n");
    let mut names = Interner::new();
    let mut errors = |path| dartforge_elements::load::load_lenient(path, &sdk, None, &mut names).1;
    assert!(errors(&one).is_empty());
    let found = errors(&twice);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].code.unwrap().info().name, "duplicate_part");
    let found = errors(&two);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("part of more than one library"));
}

/// `part of` with a URI names the file of the `part` directive: the forms that the VM of
/// 3.6.2 and of 3.14.5 accepts. Otherwise the error is at the `part` directive, with the words
/// of `dart analyze` 3.6.2.
///
/// A compilation takes the library by its URI, and the analysis by its file
/// ([`dartforge_elements::sdk::SdkLayout::libraries_by_uri`]).
#[test]
fn part_of_names_the_file_that_includes_it() {
    let dir = tempdir().unwrap();
    let mut sdk = empty_sdk(dir.path());
    let proj = dir.path().canonicalize().unwrap().join("proj");
    fs::create_dir_all(proj.join("lib/src")).unwrap();
    fs::create_dir_all(proj.join("bin/src")).unwrap();
    let config = proj.join("package_config.json");
    fs::write(
        &config,
        r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"./","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    let mut names = Interner::new();
    let mut errors = |by_uri: bool, folder: &str, library: &str, part: &str| {
        sdk.libraries_by_uri = by_uri;
        let main = proj.join(folder).join("a.dart");
        fs::write(&main, format!("{library}part 'src/p.dart';\n")).unwrap();
        fs::write(proj.join(folder).join("src/p.dart"), part).unwrap();
        let (_, errors) =
            dartforge_elements::load::load_lenient(&main, &sdk, Some(&config), &mut names);
        for e in &errors {
            assert_eq!(e.span.start as usize, library.len() + "part ".len());
        }
        let text = |m: &str| {
            m.rsplit_once(": ")
                .map_or(m.to_string(), |(_, m)| m.to_string())
        };
        errors.iter().map(|e| text(&e.message)).collect::<Vec<_>>()
    };
    let file_uri = |path: &str| url::Url::from_file_path(proj.join(path)).unwrap();
    for (folder, library, part) in [
        ("lib", "", "part of 'package:p/a.dart';\n".to_string()),
        ("lib", "", "part of '../a.dart';\n".to_string()),
        ("lib", "", "part of './x/../../a.dart';\n".to_string()),
        ("lib", "", "part of '/a.dart';\n".to_string()),
        ("lib", "library l.m;\n", "part of l.m;\n".to_string()),
        (
            "lib",
            "library l;\n",
            "part of 'package:p/a.dart';\n".to_string(),
        ),
        ("bin", "", "part of '../a.dart';\n".to_string()),
        (
            "bin",
            "",
            format!("part of '{}';\n", file_uri("bin/a.dart")),
        ),
    ] {
        for by_uri in [true, false] {
            let found = errors(by_uri, folder, library, &part);
            assert_eq!(found, [""; 0], "{by_uri} {library}{part}");
        }
    }
    let other =
        "Expected this library to be part of 'package:p/a.dart', not 'package:p/src/p.dart'.";
    for (library, part, message) in [
        (
            "library l;\n",
            "part of l.m;\n".to_string(),
            "Expected this library to be part of 'l', not 'l.m'.",
        ),
        (
            "",
            "part of l.m;\n".to_string(),
            "The library is unnamed. A URI is expected, not a library name 'l.m', in the part-of directive.",
        ),
        (
            "library l;\n",
            "part of 'package:p/b.dart';\n".to_string(),
            other,
        ),
        ("", "part of 'a.dart';\n".to_string(), other),
        ("", "part of '${x}.dart';\n".to_string(), other),
        (
            "",
            "int x = 1;\n".to_string(),
            "The included part 'package:p/src/p.dart' must have a part-of directive.",
        ),
    ] {
        for by_uri in [true, false] {
            let found = errors(by_uri, "lib", library, &part);
            assert_eq!(found, [message], "{by_uri} {library}{part}");
        }
    }
    // For a compilation the library is `package:p/a.dart`, whatever its file is.
    let by_file = format!("part of '{}';\n", file_uri("lib/a.dart"));
    assert_eq!(errors(true, "lib", "", &by_file), [other]);
    assert_eq!(errors(false, "lib", "", &by_file), [""; 0]);
}

/// For the analysis, `part of` names a file, whatever address it has: a part inside a
/// package may name its library by the `file:` address, as in `dart analyze` 3.6.2 and
/// 3.14.5. A part of another library is no unit (FE81).
#[test]
fn part_of_names_a_file_for_the_analysis() {
    let dir = tempdir().unwrap();
    let mut sdk = empty_sdk(dir.path());
    sdk.only_own_parts = true;
    let proj = dir.path().canonicalize().unwrap().join("proj");
    fs::create_dir_all(proj.join("lib")).unwrap();
    let config = proj.join("package_config.json");
    fs::write(
        &config,
        r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"./","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    let main = proj.join("lib/a.dart");
    fs::write(&main, "part 'p.dart';\n").unwrap();
    let own = url::Url::from_file_path(&main).unwrap();
    for (part_of, accepted) in [
        (own.as_str(), true),
        ("PACKAGE:p/a.dart", true),
        ("a.dart?q", true),
        ("a.dart/", true),
        ("a.dart#", false),
        ("b.dart", false),
        ("${x}.dart", false),
    ] {
        fs::write(proj.join("lib/p.dart"), format!("part of '{part_of}';\n")).unwrap();
        let mut names = Interner::new();
        let (program, errors) =
            dartforge_elements::load::load_lenient(&main, &sdk, Some(&config), &mut names);
        assert_eq!(errors.is_empty(), accepted, "{part_of}: {errors:?}");
        let library = program
            .libraries
            .iter()
            .find(|l| l.uri == "package:p/a.dart")
            .unwrap();
        let (units, foreign) = if accepted { (2, 0) } else { (1, 1) };
        assert_eq!(library.units.len(), units, "{part_of}");
        assert_eq!(library.foreign_parts.len(), foreign, "{part_of}");
    }
    // Outside a package, where the empty fragment is none.
    let main = proj.join("bin/a.dart");
    fs::create_dir_all(proj.join("bin")).unwrap();
    fs::write(&main, "part 'p.dart';\n").unwrap();
    for (part_of, accepted) in [
        ("a.dart?", true),
        ("a.dart#", true),
        ("a.dart?q", true),
        ("a.dart/", true),
        ("a.dart#f", false),
        ("package:p/a.dart", false),
    ] {
        fs::write(proj.join("bin/p.dart"), format!("part of '{part_of}';\n")).unwrap();
        let mut names = Interner::new();
        let (_, errors) =
            dartforge_elements::load::load_lenient(&main, &sdk, Some(&config), &mut names);
        assert_eq!(errors.is_empty(), accepted, "{part_of}: {errors:?}");
    }
}

/// A file that two packages reach (`q` is a link to `p`) is two files for `part of`; the
/// results are those of the VM of 3.6.2 and of 3.14.5.
#[cfg(unix)]
#[test]
fn part_of_in_a_file_with_two_package_names() {
    let dir = tempdir().unwrap();
    let sdk = empty_sdk(dir.path());
    let root = dir.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("p/lib/src")).unwrap();
    fs::create_dir_all(root.join("q")).unwrap();
    std::os::unix::fs::symlink(root.join("p/lib"), root.join("q/lib")).unwrap();
    let config = root.join("package_config.json");
    fs::write(
        &config,
        r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"p/","packageUri":"lib/","languageVersion":"3.6"},{"name":"q","rootUri":"q/","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    let main = root.join("main.dart");
    let mut names = Interner::new();
    let mut accepted = |library: &str, part: &str, part_of: &str| {
        fs::write(&main, format!("import '{library}';\n")).unwrap();
        fs::write(root.join("p/lib/a.dart"), format!("part '{part}';\n")).unwrap();
        fs::write(
            root.join("p/lib/src/p.dart"),
            format!("part of '{part_of}';\n"),
        )
        .unwrap();
        dartforge_elements::load::load_lenient(&main, &sdk, Some(&config), &mut names)
            .1
            .is_empty()
    };
    let (p, q) = ("package:p/a.dart", "package:q/a.dart");
    for (part, part_of, by_p, by_q) in [
        ("src/p.dart", q, false, true),
        ("package:q/src/p.dart", p, true, false),
        ("package:q/src/p.dart", "../a.dart", false, true),
        ("package:q/src/p.dart", q, false, true),
    ] {
        assert_eq!(accepted(p, part, part_of), by_p, "{part} {part_of} by p");
        assert_eq!(accepted(q, part, part_of), by_q, "{part} {part_of} by q");
    }
}

/// `package:p/a.dart` and the file `lib/a.dart` asked for by its path are one
/// library for the analysis and two in a compilation (FE66);
/// in a library of a package, `..` stops at the root of the package (FE67).
#[test]
fn a_file_of_a_package_by_two_addresses() {
    let tmp = tempdir().unwrap();
    let mut sdk = empty_sdk(tmp.path());
    let proj = tmp.path().canonicalize().unwrap().join("proj");
    fs::create_dir_all(proj.join("lib/src")).unwrap();
    fs::create_dir_all(proj.join("bin")).unwrap();
    fs::create_dir_all(proj.join(".dart_tool")).unwrap();
    let config = proj.join(".dart_tool/package_config.json");
    let write = |path: &str, text: &str| fs::write(proj.join(path), text).unwrap();
    write(
        ".dart_tool/package_config.json",
        r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    );
    write("lib/a.dart", "import 'src/b.dart';\npart 'src/p.dart';\n");
    write("lib/src/p.dart", "part of '../a.dart';\nclass P {}\n");
    write("lib/src/b.dart", "class B {}\n");
    write("lib/src/c.dart", "import '../../src/b.dart';\n");
    write(
        "bin/main.dart",
        "import 'package:p/a.dart';\nimport '../lib/a.dart' as a;\nimport 'package:p/src/c.dart';\n",
    );
    let mut names = Interner::new();
    let mut uris = |entry: &str, sdk: &SdkLayout| {
        let entry = proj.join(entry);
        let (program, errors) =
            dartforge_elements::load::load_lenient(&entry, sdk, Some(&config), &mut names);
        let root = url::Url::from_directory_path(&proj).unwrap().to_string();
        let uris = program.libraries.iter().skip(1);
        let mut uris: Vec<_> = uris.map(|l| l.uri.replace(&root, "/")).collect();
        uris.sort();
        (uris, errors.len())
    };
    let one = [
        "/bin/main.dart",
        "package:p/a.dart",
        "package:p/src/b.dart",
        "package:p/src/c.dart",
    ];
    let two = [
        &["/bin/main.dart", "/lib/a.dart", "/lib/src/b.dart"],
        &one[1..],
    ]
    .concat();
    assert_eq!(
        uris("bin/main.dart", &sdk),
        (one.map(str::to_string).to_vec(), 0)
    );
    sdk.libraries_by_uri = true;
    let two: Vec<_> = two.into_iter().map(str::to_string).collect();
    assert_eq!(uris("bin/main.dart", &sdk), (two, 0));
    // The entry inside `lib/` is the library of the package.
    let entry = ["package:p/a.dart", "package:p/src/b.dart"].map(str::to_string);
    assert_eq!(uris("lib/a.dart", &sdk), (entry.to_vec(), 0));
    // The generated files too, and what they import beside them.
    let generated = ".dart_tool/build/generated/p";
    fs::create_dir_all(proj.join(generated).join("lib")).unwrap();
    write(&format!("{generated}/lib/g.dart"), "import 'src/b.dart';\n");
    write(
        "bin/main.dart",
        "import 'package:p/g.dart';\nimport '../lib/g.dart' as g;\n",
    );
    let expected = [
        "/bin/main.dart",
        "/lib/g.dart",
        "/lib/src/b.dart",
        "package:p/g.dart",
        "package:p/src/b.dart",
    ];
    assert_eq!(
        uris("bin/main.dart", &sdk),
        (expected.map(str::to_string).to_vec(), 0)
    );
    // `package:p/src/d.dart` with `../lib/a.dart` asks for `lib/lib/a.dart`.
    write("lib/src/d.dart", "import '../../lib/a.dart';\n");
    write("bin/main.dart", "import 'package:p/src/d.dart';\n");
    assert_eq!(uris("bin/main.dart", &sdk).1, 1);
}

/// A `package:` address is read as `Uri.parse` does, and the files found are
/// those of the official compiler and of `dart analyze`, 3.6.2 and 3.14.5 (FE80).
#[test]
fn package_addresses_as_the_official_tools_read_them() {
    let tmp = tempdir().unwrap();
    let mut sdk = empty_sdk(tmp.path());
    let proj = tmp.path().canonicalize().unwrap().join("proj");
    fs::create_dir_all(proj.join("lib/src")).unwrap();
    fs::create_dir_all(proj.join("test")).unwrap();
    fs::create_dir_all(proj.join(".dart_tool")).unwrap();
    let config = proj.join(".dart_tool/package_config.json");
    fs::write(
        &config,
        r#"{"configVersion":2,"packages":[{"name":"p3","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    fs::write(proj.join("lib/c.dart"), "int c = 1;\n").unwrap();
    for by_uri in [false, true] {
        sdk.libraries_by_uri = by_uri;
        for folder in ["lib/src", "test"] {
            let found = |directive: &str| {
                let entry = proj.join(folder).join("m.dart");
                fs::write(&entry, directive).unwrap();
                let mut names = Interner::new();
                let (program, errors) =
                    dartforge_elements::load::load_lenient(&entry, &sdk, Some(&config), &mut names);
                let c = program
                    .libraries
                    .iter()
                    .any(|l| l.uri == "package:p3/c.dart");
                assert_eq!(c, errors.is_empty(), "{directive}: {errors:?}");
                c
            };
            for address in [
                "package:p3/c.dart",
                "Package:p3/c.dart",
                "PACKAGE:p3/c.dart",
                "package:%703/c.dart",
                "package:p3/%63.dart",
                "package:./p3/c.dart",
                "package:p3/src/../c.dart",
                "package:p3/src/%2e%2E/c.dart",
            ] {
                assert!(found(&format!("import '{address}';\n")), "{address}");
                assert!(found(&format!("export '{address}';\n")), "{address}");
            }
            for address in [
                "package:P3/c.dart",
                "package:p3/c.dart#f",
                "package:p3/../c.dart",
                "package:p3/../lib/c.dart",
                "package:p3/../../p3/lib/c.dart",
                "package:/c.dart",
                "package:p3//c.dart",
            ] {
                assert!(!found(&format!("import '{address}';\n")), "{address}");
                assert!(!found(&format!("export '{address}';\n")), "{address}");
            }
            // The official compiler finds no file here, and `dart analyze` does.
            let relative = if folder == "test" { "../lib" } else { ".." };
            for address in [
                "package:p3/c.dart?q",
                "package:p3/c.dart/",
                "package:/p3/c.dart",
                "package:p3/../p3/c.dart",
                &format!("{relative}/c.dart?q"),
                &format!("{relative}/c.dart?q/../x"),
                &format!("{relative}/c.dart?x:y"),
                &format!("{relative}/c.dart/"),
            ] {
                let directive = format!("import '{address}';\n");
                assert_eq!(found(&directive), !by_uri, "{address}");
            }
        }
    }
    // The part, its `part of` and a relative address with a fragment.
    fs::write(proj.join("lib/l.dart"), "part 'Package:p3/q.dart';\n").unwrap();
    fs::write(proj.join("lib/q.dart"), "part of 'PACKAGE:%703/l.dart';\n").unwrap();
    fs::write(proj.join("lib/r.dart"), "import 'c.dart#f';\n").unwrap();
    fs::write(proj.join("lib/s.dart"), "import 'c.dart#x:y';\n").unwrap();
    for (entry, errors) in [("lib/l.dart", 0), ("lib/r.dart", 1), ("lib/s.dart", 1)] {
        let mut names = Interner::new();
        let (_, found) = dartforge_elements::load::load_lenient(
            &proj.join(entry),
            &sdk,
            Some(&config),
            &mut names,
        );
        assert_eq!(found.len(), errors, "{entry}: {found:?}");
    }
}

/// The address of a library of the SDK is read as `Uri.parse` does too. Only `dart
/// analyze` takes the `/` at the end (3.6.2 and 3.14.5).
#[test]
fn dart_addresses_as_the_official_tools_read_them() {
    let tmp = tempdir().unwrap();
    let mut sdk = empty_sdk(tmp.path());
    let entry = tmp.path().join("m.dart");
    for by_uri in [false, true] {
        sdk.libraries_by_uri = by_uri;
        for (address, found) in [
            ("dart:core", true),
            ("Dart:core", true),
            ("DART:%63ore", true),
            ("dart:./core", true),
            ("dart:core/", !by_uri),
            ("dart:core?", false),
            ("dart:core#", false),
            ("dart:x/../core", false),
            ("dart:Core", false),
        ] {
            fs::write(&entry, format!("import '{address}';\n")).unwrap();
            let mut names = Interner::new();
            let (_, errors) =
                dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut names);
            assert_eq!(errors.is_empty(), found, "{address}: {errors:?}");
        }
    }
}

/// A directive names a file with a `file:` address or with escapes, as in the
/// VM and in dart2js, and every spelling is one library (FE64).
#[test]
fn directives_with_file_addresses_and_escapes() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();
    let proj = tmp.path().canonicalize().unwrap().join("proj");
    fs::create_dir_all(proj.join("lib/x y")).unwrap();
    fs::create_dir_all(proj.join(".dart_tool")).unwrap();
    fs::create_dir_all(proj.join("bin/a b")).unwrap();
    let root = url::Url::from_directory_path(proj.join("bin")).unwrap();
    fs::write(
        proj.join(".dart_tool/package_config.json"),
        r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    fs::write(proj.join("lib/x y/c.dart"), "class C {}\n").unwrap();
    fs::write(
        proj.join("lib/d.dart"),
        "import 'x%20y/c.dart';\nimport 'x y/c.dart';\nC d() => C();\n",
    )
    .unwrap();
    fs::write(proj.join("bin/a b/l.dart"), "class L {}\n").unwrap();
    fs::write(
        proj.join("bin/a b/part.dart"),
        "part of '../main.dart';\nint p() => 1;\n",
    )
    .unwrap();
    fs::write(
        proj.join("bin/other.dart"),
        format!("part of '{root}main.dart';\nint q() => 1;\n"),
    )
    .unwrap();
    fs::write(
        proj.join("bin/main.dart"),
        format!(
            "import 'a b/l.dart' as a;\nimport 'a%20b/l.dart' as b;\n\
             import '{root}a%20b/l.dart' as c;\nimport '{root}a%20b/../a%20b/l.dart' as d;\n\
             import 'package:p/x%20y/c.dart' as e;\nimport 'package:p/x y/c.dart' as f;\n\
             import 'package:p/d.dart' as g;\n\
             part '{root}a%20b/part.dart';\npart 'other.dart';\n\
             void main() {{ p(); q(); }}\n"
        ),
    )
    .unwrap();
    let config = proj.join(".dart_tool/package_config.json");
    let entry = proj.join("bin/main.dart");
    let prog = load(&entry, &sdk, Some(&config), &mut interner).expect("loading failed");
    let with = |name: &str| {
        let libraries = prog.libraries.iter();
        libraries.filter(|l| l.uri.ends_with(name)).count()
    };
    assert_eq!((with("l.dart"), with("c.dart")), (1, 1));
    let main = prog
        .libraries
        .iter()
        .find(|l| l.uri.ends_with("main.dart"))
        .expect("the entry");
    assert_eq!(main.units.len(), 3, "the parts entered the library");
}

/// `part 'package:p/x.dart'` (`diff_match_patch`,
/// docs/NATIVO-PROJETOS-REAIS.md C5): the part's absolute URI goes to the
/// `package_config`, like an `import`'s; before, it was joined to the
/// library's directory (`lib/src/package:p/…`).
#[test]
fn part_by_package_uri() {
    let tmp = tempdir().unwrap();
    let sdk = empty_sdk(tmp.path());
    let mut interner = Interner::new();
    let proj = tmp.path().join("proj");
    fs::create_dir_all(proj.join("lib/src/sub")).unwrap();
    fs::create_dir_all(proj.join(".dart_tool")).unwrap();
    fs::create_dir_all(proj.join("bin")).unwrap();
    fs::write(
        proj.join("pubspec.yaml"),
        "name: p\nenvironment:\n  sdk: ^3.6.0\n",
    )
    .unwrap();
    fs::write(
        proj.join(".dart_tool/package_config.json"),
        r#"{"configVersion":2,"packages":[{"name":"p","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}"#,
    )
    .unwrap();
    fs::write(
        proj.join("lib/src/a.dart"),
        "library a;\npart 'package:p/src/sub/b.dart';\nint f() => g();\n",
    )
    .unwrap();
    fs::write(
        proj.join("lib/src/sub/b.dart"),
        "part of a;\nint g() => 1;\n",
    )
    .unwrap();
    fs::write(
        proj.join("bin/main.dart"),
        "import 'package:p/src/a.dart';\nvoid main() { f(); }\n",
    )
    .unwrap();
    let config = proj.join(".dart_tool/package_config.json");
    let prog = load(
        &proj.join("bin/main.dart"),
        &sdk,
        Some(&config),
        &mut interner,
    )
    .expect("loading failed");
    let a = prog
        .libraries
        .iter()
        .find(|l| l.uri == "package:p/src/a.dart")
        .expect("library a");
    assert_eq!(a.units.len(), 2, "the part entered the library");
    let g = interner.intern("g");
    assert!(a.declared.contains_key(&g));
}
