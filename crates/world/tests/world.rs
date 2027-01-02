//! The closed world over a real program (`tests/programs/cases.dart`), with
//! assertions by element name. Compiles against the SDK: `--ignored`.

use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, Program, VariableId,
};
use dartforge_intern::Interner;
use dartforge_world::{
    ClassLevel, Hierarchy, Roots, World, WorldInput, check_consistency, compute,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

struct Case<'a> {
    p: &'a Program,
    i: &'a Interner,
    m: &'a World,
}

impl Case<'_> {
    fn class(&self, name: &str) -> ClassId {
        (0..self.p.classes.len())
            .map(|i| ClassId(i as u32))
            .find(|c| {
                !self.p.library(self.p.class(*c).library).is_sdk
                    && self.i.resolve(self.p.class(*c).name) == name
            })
            .unwrap_or_else(|| panic!("class {name}"))
    }
    /// `C.m` (class member), `ext:m` (extension member) or `m` (top-level).
    fn function(&self, name: &str) -> FunctionElementId {
        let (class, member) = match name.split_once('.') {
            Some((c, m)) => (Some(self.class(c)), m),
            None => (None, name),
        };
        let ext = member.strip_prefix("ext:");
        let member = ext.unwrap_or(member);
        (0..self.p.functions.len())
            .map(|i| FunctionElementId(i as u32))
            .find(|f| {
                let func = self.p.function(*f);
                !self.p.library(func.library).is_sdk
                    && self.i.resolve(func.name) == member
                    && func.class == class
                    && func.extension.is_some() == ext.is_some()
            })
            .unwrap_or_else(|| panic!("function {name}"))
    }
    fn variable(&self, name: &str) -> VariableId {
        (0..self.p.variables.len())
            .map(|i| VariableId(i as u32))
            .find(|v| {
                !self.p.library(self.p.variable(*v).library).is_sdk
                    && self.i.resolve(self.p.variable(*v).name) == name
            })
            .unwrap_or_else(|| panic!("variable {name}"))
    }
    fn live(&self, name: &str) -> bool {
        self.m.is_live_function(self.function(name))
    }
    /// `C.m` by kind: `write` picks the setter (`set m`), otherwise the
    /// getter/method. Tells them apart by `FunctionKind`, because both are
    /// named `m`.
    fn live_kind(&self, name: &str, write: bool) -> bool {
        use dartforge_elements::model::FunctionKind;
        let (class, member) = match name.split_once('.') {
            Some((c, m)) => (Some(self.class(c)), m),
            None => (None, name),
        };
        let f = (0..self.p.functions.len())
            .map(|i| FunctionElementId(i as u32))
            .find(|f| {
                let func = self.p.function(*f);
                !self.p.library(func.library).is_sdk
                    && self.i.resolve(func.name) == member
                    && func.class == class
                    && matches!(func.kind, FunctionKind::Setter) == write
            })
            .unwrap_or_else(|| panic!("function {name} (write={write})"));
        self.m.is_live_function(f)
    }
    fn level(&self, name: &str) -> ClassLevel {
        self.m.class_level(self.class(name))
    }
}

#[test]
#[ignore = "compiles against the SDK; run with --ignored"]
fn closed_world_cases() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/cases.dart");
    let (r, _) = dartforge_emit_js::compile_with(&file, None, None, &Default::default(), |a| {
        let e = WorldInput {
            program: a.program,
            interner: a.interner,
            table: a.table,
            outline: a.outline,
            bodies: a.bodies,
        };
        let mut roots = Roots::default();
        let lib = a.program.entry.expect("entry library");
        let main = a.interner.lookup("main").unwrap();
        let Some(Element::Function(f)) = a
            .program
            .library(lib)
            .declared
            .get(&main)
            .and_then(|b| b.getter)
        else {
            panic!("main")
        };
        roots.functions.push(f);
        roots.selectors.push("toJson".into());
        let m = compute(e, &roots);
        let c = Case {
            p: a.program,
            i: a.interner,
            m: &m,
        };
        let mut errors: Vec<String> = Vec::new();
        let mut check = |cond: bool, o: &str| {
            if !cond {
                errors.push(o.to_string());
            }
        };
        // dynamic by name, in every instantiated class
        check(
            c.live("A.f") && c.live("B.f"),
            "A.f and B.f live (dynamic d.f())",
        );
        check(!c.live("A.g") && !c.live("A.morto"), "A.g and A.morto dead");
        check(
            c.level("NaoInstanciada") == ClassLevel::Dead && !c.live("NaoInstanciada.f"),
            "non-instantiated class dead even with a live selector",
        );
        check(
            c.level("SoTipo") == ClassLevel::Type,
            "class only in `is` is Tipo",
        );
        check(
            c.level("I") == ClassLevel::Type,
            "implemented interface is Tipo",
        );
        // SDK and Object protocol
        check(
            c.live("Comp.compareTo"),
            "compareTo live through Comparable (rule i)",
        );
        check(c.live("Comp.toString"), "toString live (rule ii)");
        check(!c.live("Comp.naoUsado"), "Comp.naoUsado dead");
        check(c.live("Nsm.noSuchMethod"), "noSuchMethod live");
        // super, mixin
        check(
            c.live("Base.s") && c.level("Base") == ClassLevel::Instantiated,
            "Base.s live through the chain",
        );
        check(
            c.live("M.doMixin") && !c.live("M.mixinMorto"),
            "mixin member by selector",
        );
        // statics and top-level
        check(
            c.live("Estat.usado") && !c.live("Estat.naoUsado"),
            "used static live, the other dead",
        );
        check(
            c.m.is_live_variable(c.variable("contador")),
            "static read/written live",
        );
        check(
            c.live("topoUsado") && !c.live("topoMorto") && !c.live("topoMorto2"),
            "top-level functions",
        );
        check(
            !c.m.is_live_variable(c.variable("preguicoso")),
            "unread top-level variable dead",
        );
        check(
            c.level("Cor") == ClassLevel::Instantiated,
            "used enum instantiated",
        );
        // extension
        check(
            c.live("ext:grita") && !c.live("ext:cala"),
            "extension members by name",
        );
        check(
            c.live("Rio.corre") && c.live("Rio.some") && c.live("ext:rola"),
            "class members and the extension member called on its `on` type live",
        );
        check(
            !c.live("ext:corre") && !c.live("ext:some"),
            "extension members dead under a call on another class or a dynamic call",
        );
        {
            use dartforge_elements::model::FunctionKind;
            let accessors: Vec<(FunctionKind, bool)> = (0..a.program.functions.len())
                .map(|i| FunctionElementId(i as u32))
                .filter(|f| {
                    let func = a.program.function(*f);
                    func.extension.is_some_and(|e| {
                        a.program
                            .extension(e)
                            .name
                            .is_some_and(|n| a.interner.resolve(n) == "ESaco")
                    }) && a.interner.resolve(func.name).trim_end_matches('=') == "cheio"
                })
                .map(|f| (a.program.function(f).kind, m.is_live_function(f)))
                .collect();
            check(
                accessors.len() == 2 && accessors.iter().all(|(_, live)| *live),
                "getter and setter of an extension accessor live under `+=` and `++`",
            );
        }
        check(
            c.live("Converted.call") && !c.live("Silent.call"),
            "inherited call of an extension type live where its value becomes a function",
        );
        // constructors
        check(
            c.level("Fab") == ClassLevel::Instantiated && c.live("Fab._"),
            "redirecting factory instantiates the target",
        );
        check(c.m.ctor_tearoff(c.function("Tear.")), "constructor tearoff");
        check(
            c.level("ConstUsada") == ClassLevel::Instantiated
                && c.level("ConstMorta") == ClassLevel::Dead,
            "used and unused const",
        );
        check(
            c.level("Json") == ClassLevel::Dead,
            "unreferenced class dead",
        );
        // selector kind: read and write are independent
        check(
            c.live_kind("SoLeitura.v", false) && !c.live_kind("SoLeitura.v", true),
            "read getter lives, never-written setter dies",
        );
        check(
            c.live_kind("SoEscrita.w", true) && !c.live_kind("SoEscrita.w", false),
            "written setter lives, never-read getter dies",
        );
        // restriction by receiver type: `toca` on `Sopro` does not keep `Flauta`'s `toca`
        check(
            c.live("Sopro.toca") && c.live("Gaita.toca"),
            "toca live in the receiver's cone (base and subclass)",
        );
        check(
            !c.live("Flauta.toca") && !c.live("Flauta.assobia"),
            "toca/assobia dead in the disjoint instantiated class",
        );
        check(
            c.level("Flauta") == ClassLevel::Instantiated,
            "Flauta instantiated even with its members pruned",
        );
        // dry-run check and determinism
        let inc = check_consistency(e, &roots, &m);
        check(inc.is_empty(), &format!("consistency check: {inc:?}"));
        let mut perm = roots.clone();
        perm.selectors.insert(0, "toJson".into());
        let m2 = compute(e, &perm);
        let same = (0..a.program.functions.len()).all(|i| {
            m.is_live_function(FunctionElementId(i as u32))
                == m2.is_live_function(FunctionElementId(i as u32))
        }) && (0..a.program.classes.len())
            .all(|i| m.class_level(ClassId(i as u32)) == m2.class_level(ClassId(i as u32)));
        check(same, "determinism");
        Ok(errors)
    })
    .expect("compilation");
    assert!(r.is_empty(), "failures:\n{}", r.join("\n"));
}

#[test]
#[ignore = "compiles against the SDK (bodies inferred); run with --ignored"]
fn always_null_parameters() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/null_params.dart");
    let (r, _) = dartforge_emit_js::compile_with_options(
        &file,
        None,
        None,
        &Default::default(),
        None,
        dartforge_emit_js::SdkBodies::Inferred {
            legacy_browsers: false,
        },
        |a| {
            let e = WorldInput {
                program: a.program,
                interner: a.interner,
                table: a.table,
                outline: a.outline,
                bodies: a.bodies,
            };
            let mut roots = Roots::default();
            let lib = a.program.entry.expect("entry library");
            let main = a.interner.lookup("main").unwrap();
            let Some(Element::Function(f)) = a
                .program
                .library(lib)
                .declared
                .get(&main)
                .and_then(|b| b.getter)
            else {
                panic!("main")
            };
            roots.functions.push(f);
            let options = dartforge_world::Options {
                include_sdk: true,
                preserve_constant_conditions: false,
                without_asserts: true,
                without_records: false,
                without_host_values: false,
                without_legacy: false,
                without_dynamic_named: false,
                without_function_targets: false,
                without_generic_functions: false,
                without_functions: false,
            };
            let mut computation = dartforge_world::Computation::new(e, options);
            computation.seed(&roots);
            let m = computation.world();
            // What a restart keeps does not show in the next world.
            computation.restart(options);
            computation.seed(&roots);
            let again = computation.world();
            for i in 0..a.program.functions.len() as u32 {
                let f = dartforge_elements::model::FunctionElementId(i);
                assert_eq!(again.is_live_function(f), m.is_live_function(f), "{f:?}");
            }
            for i in 0..a.program.classes.len() as u32 {
                let c = dartforge_elements::model::ClassId(i);
                assert_eq!(again.class_level(c), m.class_level(c), "{c:?}");
            }
            let c = Case {
                p: a.program,
                i: a.interner,
                m: &m,
            };
            let mut errors: Vec<String> = Vec::new();
            for dead in [
                "deadStatic",
                "deadCtor",
                "deadVirtual",
                "deadAfterReturn",
                "deadChained",
                "Config._build",
            ] {
                if c.live(dead) {
                    errors.push(format!("{dead} should be dead"));
                }
            }
            for live in [
                "liveTitle",
                "liveTearOff",
                "liveDynamic",
                "liveWritten",
                "liveDefault",
                "liveVirtual",
            ] {
                if !c.live(live) {
                    errors.push(format!("{live} should be live"));
                }
            }
            let mut proved: Vec<&str> = m
                .null_params()
                .iter()
                .filter(|k| !a.program.unit(k.unit).uri.starts_with("dart:"))
                .map(|k| a.interner.resolve(k.name))
                .collect();
            proved.sort_unstable();
            let expected = [
                "extra", "extra", "extra", "mode", "suffix", "suffix", "suffix", "tag",
            ];
            if proved != expected {
                errors.push(format!("proved {proved:?}, expected {expected:?}"));
            }
            Ok(errors)
        },
    )
    .expect("compilation");
    assert!(r.is_empty(), "failures:\n{}", r.join("\n"));
}

/// The units of the file in parts: what the code of each element may use is in
/// the initial file, in its unit or in one that every import of it also loads.
/// The units of `functions` and `classes` in `corpus/js/<program>`, each with the
/// prefixes of its imports, that are not the expected ones.
fn wrong_units(program: &str, functions: &[(&str, &str)], classes: &[(&str, &str)]) -> Vec<String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/js")
        .join(program)
        .join("main.dart");
    let options = dartforge_world::Options {
        include_sdk: true,
        preserve_constant_conditions: false,
        without_asserts: true,
        without_records: false,
        without_host_values: false,
        without_legacy: false,
        without_dynamic_named: false,
        without_function_targets: false,
        without_generic_functions: false,
        without_functions: false,
    };
    let (errors, _) = dartforge_emit_js::compile_with_options(
        &file,
        None,
        None,
        &Default::default(),
        None,
        dartforge_emit_js::SdkBodies::Inferred {
            legacy_browsers: false,
        },
        |a| {
            let e = WorldInput {
                program: a.program,
                interner: a.interner,
                table: a.table,
                outline: a.outline,
                bodies: a.bodies,
            };
            let mut roots = Roots::default();
            let main = a.interner.lookup("main").unwrap();
            let entry = a.program.library(a.program.entry.expect("entry library"));
            let Some(Element::Function(f)) = entry.declared.get(&main).and_then(|b| b.getter)
            else {
                panic!("main")
            };
            roots.functions.push(f);
            let mut whole = dartforge_world::Computation::new(e, options);
            whole.record_edges();
            whole.seed(&roots);
            let world = whole.world();
            let mut initial = dartforge_world::Computation::with_basis(e, whole.basis(), options);
            initial.split_deferred();
            initial.seed(&roots);
            let units = whole.units(&initial.world());
            let c = Case {
                p: a.program,
                i: a.interner,
                m: &world,
            };
            let prefixes = |u: u32| -> String {
                if u == 0 {
                    return "initial".into();
                }
                let set = units.sets[u as usize - 1].iter();
                set.map(|&k| units.imports[k as usize].rsplit("::").next().unwrap())
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let mut errors: Vec<String> = Vec::new();
            let mut check = |name: &str, unit: u32, expected: &str| {
                let got = prefixes(unit);
                if got != expected {
                    errors.push(format!("{name}: {got}, expected {expected}"));
                }
            };
            for (name, expected) in functions {
                check(name, units.function(c.function(name)), expected);
            }
            for (name, expected) in classes {
                check(name, units.class(c.class(name)), expected);
            }
            Ok(errors)
        },
    )
    .expect("compilation");
    errors
}

#[test]
#[ignore = "compiles against the SDK (bodies inferred); run with --ignored"]
fn units_of_deferred_imports() {
    let every = "nested a b c";
    let wrong = wrong_units(
        "1227_parts_that_need_code_of_each_other",
        &[
            // In the initial file, by what it runs.
            ("isKind", "initial"),
            // Of a branch that only the arguments of a part take.
            ("helper", every),
            ("other", every),
            ("ofAlias", every),
            ("ofAliasField", every),
            // Of a member of an object of the initial file.
            ("ofGo", every),
            ("ofSub", every),
            ("ofMixedIn", every),
            ("ofDynamic", every),
            ("ofOptional", every),
            // Of a class that the initial file has and only parts make.
            ("ofSuperclass", "a b"),
            // Of a class that only parts use.
            ("ofChainMixin", "a b"),
            ("ofInner", "nested"),
        ],
        &[
            ("Plain", "initial"),
            ("Thing", "initial"),
            ("Chain", "a b"),
            // With `Chain`, which the import that only reads a static of it
            // also loads.
            ("Up", "a b"),
            ("Chained", "a b"),
            ("Inner", "nested"),
            ("Kind", "a b"),
        ],
    );
    assert!(wrong.is_empty(), "failures:\n{}", wrong.join("\n"));
}

/// An access through a deferred prefix takes with its import all that it uses.
#[test]
#[ignore = "compiles against the SDK (bodies inferred); run with --ignored"]
fn units_of_deferred_accesses() {
    let every = "n a b c x";
    let wrong = wrong_units(
        "1261_objects_made_through_a_deferred_prefix",
        &[
            // Of a constructor that a part calls through its own prefix.
            ("ofNested", "n b"),
            // Through a prefix of the initial file.
            ("ofDirect", "b x"),
            ("ofAliased", "b x"),
            ("ofFactory", "b x"),
            ("ofTorn", "b x"),
            ("ofField", "b x"),
            ("ofWritten", "b x"),
            // Of a member of an extension type that only a part reaches.
            ("repeated", every),
            ("run", "initial"),
        ],
        &[
            ("Nested", "n b"),
            ("Direct", "b x"),
            ("Aliased", "b x"),
            ("Made", "b x"),
            ("Meters", every),
        ],
    );
    assert!(wrong.is_empty(), "failures:\n{}", wrong.join("\n"));
}

/// The object of an extension type is where its functions first run.
#[test]
#[ignore = "compiles against the SDK (bodies inferred); run with --ignored"]
fn units_of_extension_types() {
    let wrong = wrong_units(
        "1275_extension_types_shared_with_a_deferred_library",
        &[],
        &[
            // A member runs in the initial file.
            ("Number", "initial"),
            ("Cast", "initial"),
            ("Bound", "initial"),
            // The primary constructor is a function there.
            ("Torn", "initial"),
            ("TornGeneric", "initial"),
            ("TornNamed", "initial"),
            ("TornConstant", "initial"),
            ("TornAliased", "initial"),
            ("Target", "initial"),
            ("Box", "initial"),
            // Its call is only the value.
            ("Called", "second"),
            // The value of its constant is written in place.
            ("Level", "second"),
        ],
    );
    assert!(wrong.is_empty(), "failures:\n{}", wrong.join("\n"));
}

/// The target of a weak reference is where the reference can read it, and one
/// that nothing else uses is in no part.
#[test]
#[ignore = "compiles against the SDK (bodies inferred); run with --ignored"]
fn units_of_weak_references() {
    let wrong = wrong_units(
        "1299_weak_references_and_deferred_parts",
        &[
            ("ofMain", "initial"),
            ("ofAlias", "initial"),
            ("ofVariable", "initial"),
            ("ofField", "initial"),
            ("ofChain", "initial"),
            ("chained", "initial"),
            ("ofArgument", "initial"),
            ("ofPart", "a b"),
            ("ofKept", "a b"),
            ("take", "a"),
        ],
        &[
            ("Chained", "initial"),
            ("Statics", "initial"),
            ("PartStatics", "a b"),
        ],
    );
    assert!(wrong.is_empty(), "failures:\n{}", wrong.join("\n"));
    let wrong = wrong_units(
        "../../crates/world/tests/programs/unused_weak_target",
        &[("used", "later"), ("neverUsed", "initial")],
        &[],
    );
    assert!(wrong.is_empty(), "failures:\n{}", wrong.join("\n"));
    // `dart2js` takes a constructor as a target.
    let wrong = wrong_units(
        "../../crates/world/tests/programs/weak_constructors",
        &[],
        &[
            ("OfMain", "initial"),
            ("Base", "a b"),
            ("Made", "a b"),
            ("Implicit", "a b"),
        ],
    );
    assert!(wrong.is_empty(), "failures:\n{}", wrong.join("\n"));
}

/// The default values that the `noSuchMethod` forwarders of a class pass on are
/// live, and a function among them may be called with any argument.
#[test]
#[ignore = "compiles against the SDK (bodies inferred); run with --ignored"]
fn default_values_of_forwarders() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/forwarders.dart");
    let (r, _) = dartforge_emit_js::compile_with_options(
        &file,
        None,
        None,
        &Default::default(),
        None,
        dartforge_emit_js::SdkBodies::Inferred {
            legacy_browsers: false,
        },
        |a| {
            let e = WorldInput {
                program: a.program,
                interner: a.interner,
                table: a.table,
                outline: a.outline,
                bodies: a.bodies,
            };
            let main = a.interner.lookup("main").unwrap();
            let declared = &a.program.library(a.program.entry.unwrap()).declared;
            let Some(Element::Function(f)) = declared.get(&main).and_then(|b| b.getter) else {
                panic!("main")
            };
            let mut errors: Vec<String> = Vec::new();
            for include_sdk in [false, true] {
                let options = dartforge_world::Options {
                    include_sdk,
                    ..Default::default()
                };
                let mut roots = Roots::default();
                roots.functions.push(f);
                let mut computation = dartforge_world::Computation::new(e, options);
                computation.seed(&roots);
                let m = computation.world();
                let c = Case {
                    p: a.program,
                    i: a.interner,
                    m: &m,
                };
                for (name, live) in [
                    ("passed", true),
                    ("passedByTheMixin", true),
                    ("passedByTheEnum", true),
                    ("passedByTheSuperclass", true),
                    ("passedByTheMostSpecific", true),
                    ("passedOver", false),
                    ("neverPassed", false),
                    ("neverCalled", false),
                    ("Api.call1", false),
                ] {
                    if c.live(name) != live {
                        errors.push(format!("{name}: live is not {live} (SDK: {include_sdk})"));
                    }
                }
                if c.level("Value") != ClassLevel::Instantiated {
                    errors.push(format!("Value is made (SDK: {include_sdk})"));
                }
                // The parameters are followed only with the SDK in the world.
                for (name, always) in [("x", false), ("y", include_sdk)] {
                    let name = a.interner.lookup(name).unwrap();
                    let in_program = |u| !a.program.unit(u).uri.starts_with("dart:");
                    let found =
                        (m.null_params().iter()).any(|k| k.name == name && in_program(k.unit));
                    if found != always {
                        errors.push(format!(
                            "`{}`: always null is not {always} (SDK: {include_sdk})",
                            a.interner.resolve(name)
                        ));
                    }
                }
                let missing = check_consistency(e, &roots, &m);
                if !missing.is_empty() {
                    errors.push(format!(
                        "not a fixed point: {missing:?} (SDK: {include_sdk})"
                    ));
                }
            }
            Ok(errors)
        },
    )
    .expect("compilation");
    assert!(r.is_empty(), "failures:\n{}", r.join("\n"));
}

/// `library|Class` → the supertypes the runtime's rules give it, in the same
/// form. The DDC writes them into `dart_sdk.js` as
/// `addRules(dart.typeUniverse, JSON.parse('{"core|int":{"core|num":[],…},…}'))`,
/// without `Object` and without the class itself.
fn runtime_rules(js: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut rules = BTreeMap::new();
    for part in js.split("addRules(dart.typeUniverse, JSON.parse('").skip(1) {
        let mut text = String::new();
        let mut chars = part.chars();
        while let Some(c) = chars.next() {
            match c {
                '\'' => break,
                '\\' => text.extend(chars.next()),
                c => text.push(c),
            }
        }
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("rules");
        for (class, supertypes) in parsed.as_object().expect("an object of rules") {
            // A string is a forwarding rule (`"int": "core|int"`), and a key
            // without `|` binds a type parameter (`"List.E"`).
            let Some(supertypes) = supertypes.as_object() else {
                continue;
            };
            let names = supertypes.keys().filter(|k| k.contains('|')).cloned();
            rules
                .entry(class.clone())
                .or_insert_with(BTreeSet::new)
                .extend(names);
        }
    }
    rules
}

/// The closed world's hierarchy against the runtime's, for every class of the
/// SDK: a class in the wrong place makes every proof about "all the instances
/// of this type" wrong (JS39).
#[test]
#[ignore = "compiles against the SDK; run with --ignored"]
fn hierarchy_matches_the_runtime() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let file = root.join("tests/programs/sdk_libraries.dart");
    let js = std::fs::read_to_string(root.join("../../runtime/ddc/dart_sdk.js")).expect("runtime");
    let rules = runtime_rules(&js);
    assert!(rules.len() > 1000, "only {} rules", rules.len());
    let ((compared, wrong), _) =
        dartforge_emit_js::compile_with(&file, None, None, &Default::default(), |a| {
            let p = a.program;
            let hierarchy = Hierarchy::new(p, a.interner);
            let name = |c: ClassId| {
                let class = p.class(c);
                let library = p.library(class.library).uri.trim_start_matches("dart:");
                format!("{library}|{}", a.interner.resolve(class.name))
            };
            let object = p.core.and_then(|core| {
                let name = a.interner.lookup("Object")?;
                match p.library(core).declared.get(&name)?.getter? {
                    Element::Class(c) => Some(c),
                    _ => None,
                }
            });
            let object = object.expect("Object");
            let mut wrong = Vec::new();
            let mut compared = 0;
            for i in 0..p.classes.len() {
                let c = ClassId(i as u32);
                let class = p.class(c);
                if class.kind == ClassKind::ExtensionType {
                    continue;
                }
                if !hierarchy.is_subtype(c, object) {
                    wrong.push(format!("{} is not below Object", name(c)));
                }
                if !p.library(class.library).is_sdk {
                    continue;
                }
                let ours: BTreeSet<String> = (hierarchy.supertypes(c).iter())
                    .filter(|&&s| s != c && s != object)
                    .map(|&s| name(s))
                    .collect();
                let none = BTreeSet::new();
                let theirs = rules.get(&name(c));
                compared += usize::from(theirs.is_some());
                let theirs = theirs.unwrap_or(&none);
                let less: Vec<_> = theirs.difference(&ours).collect();
                let more: Vec<_> = ours.difference(theirs).collect();
                if !less.is_empty() || !more.is_empty() {
                    wrong.push(format!("{}: missing {less:?}, extra {more:?}", name(c)));
                }
            }
            Ok((compared, wrong))
        })
        .expect("compilation");
    eprintln!("{compared} classes compared");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
