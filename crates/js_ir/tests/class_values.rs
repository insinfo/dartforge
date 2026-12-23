//! The tests of the masks of `dart2js` over the classes of a program
//! (`pkg/compiler/test/inference`): `type_mask_test`, `type_mask2_test`,
//! `type_mask_disjoint_test`, `union_type_test`, `null_flat_type_mask_test`.

use dartforge_elements::model::ClassId;
use dartforge_js_ir::value::{Classes, ConeKind, RuntimeClasses, Value, kind};

/// The classes in order: `Object`, `Null`, `String` and then those of `source`,
/// each with its superclass and what it implements or mixes in.
struct Program {
    names: Vec<&'static str>,
    classes: Classes,
}

impl Program {
    fn new(source: &[(&'static str, &str, &[&str])]) -> Program {
        let mut names = vec!["Object", "Null", "String"];
        names.extend(source.iter().map(|c| c.0));
        let find = |n: &str| ClassId(names.iter().position(|x| *x == n).unwrap() as u32);
        let mut parents = vec![None, Some(ClassId(0)), Some(ClassId(0))];
        parents.extend(source.iter().map(|c| Some(find(c.1))));
        let interfaces = |c: ClassId| match (c.0 as usize).checked_sub(3) {
            Some(i) => source[i].2.iter().map(|n| find(n)).collect(),
            None => Vec::new(),
        };
        let runtime = RuntimeClasses {
            object: ClassId(0),
            null: vec![ClassId(1)],
            int: None,
            kinds: vec![(ClassId(2), kind::STRING)],
            js_object: None,
            interop: Default::default(),
            enums: None,
        };
        let live = |c: ClassId| c.0 > 2;
        let classes = Classes::from_edges(&runtime, parents, &interfaces, &live);
        Program { names, classes }
    }
    fn class(&self, name: &str) -> ClassId {
        ClassId(self.names.iter().position(|x| *x == name).unwrap() as u32)
    }
    /// `A=` exact, `A<` subclass, `A*` subtype; `?` before the last one adds
    /// `null`; `-` is nothing and `?` alone is `null`.
    fn value(&self, text: &str) -> Value {
        match text {
            "-" => return Value::EMPTY,
            "?" => return Value::NULL,
            _ => {}
        }
        let (name, cone) = text.split_at(text.len() - 1);
        let cone = match cone {
            "=" => ConeKind::Exact,
            "<" => ConeKind::Subclass,
            _ => ConeKind::Subtype,
        };
        match name.strip_suffix('?') {
            Some(name) => self
                .classes
                .objects(self.class(name), cone)
                .with(kind::NULL),
            None => self.classes.objects(self.class(name), cone),
        }
    }
    fn union(&self, texts: &[&str]) -> Value {
        let values = texts.iter().map(|t| self.value(t));
        values.fold(Value::EMPTY, |a, b| self.classes.union(a, b))
    }
    /// The names of the classes of the objects of `v`.
    fn names(&self, v: Value) -> Vec<&'static str> {
        let mut l: Vec<_> = self
            .classes
            .classes_of(&v)
            .map(|c| self.names[c.0 as usize])
            .collect();
        l.sort_unstable();
        l.dedup();
        l
    }
}

/// `type_mask_test.dart`: `isInMask`.
#[test]
fn containment() {
    let p = Program::new(&[
        ("A", "Object", &[]),
        ("B", "A", &[]),
        ("C", "Object", &["A"]),
        ("D", "Object", &["A"]),
    ]);
    let is_in = |a: &[&str], b: &[&str]| p.classes.is_in(p.union(a), p.union(b));
    let one = ["A=", "B=", "C=", "A<", "A*"];
    let expected = [
        [true, false, false, true, true],
        [false, true, false, true, true],
        [false, false, true, false, true],
        [false, false, false, true, true],
        [false, false, false, false, true],
    ];
    for (a, row) in one.iter().zip(expected) {
        for (b, want) in one.iter().zip(row) {
            assert_eq!(is_in(&[a], &[b]), want, "{a} {b}");
        }
        assert!(is_in(&[a], &["Object<"]), "{a}");
    }
    let (abc, ab): (&[&str], &[&str]) = (&["A=", "B=", "C="], &["A=", "B="]);
    let (sub_c, any_c): (&[&str], &[&str]) = (&["A<", "C="], &["A*", "C="]);
    // The original has `subtype A` for the union of `A`, `B` and `C` too, and so
    // says it has all of `any_c`; the cones keep `D` out of it.
    for (a, b, want) in [
        (abc, any_c, true),
        (ab, any_c, true),
        (any_c, ab, false),
        (abc, sub_c, true),
        (sub_c, abc, true),
        (ab, sub_c, true),
        (sub_c, ab, false),
        (ab, &["A<"][..], true),
        (&["A<"][..], ab, true),
        (abc, &["A*"][..], true),
        (abc, &["A<"][..], false),
        (&["A<"][..], abc, true),
        (&["A=", "B?=", "C="][..], abc, false),
        (abc, &["A=", "B?=", "C="][..], true),
        (&["A?="][..], &["A=", "B?=", "C="][..], true),
        (&["A?="][..], abc, false),
        (&["B=", "C=", "D?="][..], &["B=", "C=", "D="][..], false),
        (&["B=", "C=", "D="][..], &["B=", "C=", "D?="][..], true),
        (&["B?="][..], &["B=", "C=", "D?="][..], true),
    ] {
        assert_eq!(is_in(a, b), want, "{a:?} {b:?}");
    }
}

/// `type_mask2_test.dart`: the classes a union has. The original depends on the
/// order (`TODO(37602)`) and goes up to a common supertype; it is never narrower.
#[test]
fn unions_have_their_classes_and_no_more_than_the_original() {
    let p = Program::new(&[
        ("A", "Object", &[]),
        ("B", "Object", &[]),
        ("C", "A", &[]),
        ("D", "Object", &["A"]),
        ("E", "B", &["A"]),
    ]);
    let (all, below_a): (&[&str], &[&str]) = (&["A", "B", "C", "D", "E"], &["A", "C", "D", "E"]);
    for (parts, original) in [
        (&[][..], &[][..]),
        (&["A="], &["A"]),
        (&["A=", "A="], &["A"]),
        (&["A=", "B="], &["A", "B"]),
        (&["Object<"], all),
        (&["Object<", "A="], all),
        (&["A=", "C="], &["A", "C"]),
        (&["A=", "B=", "C="], &["A", "B", "C"]),
        (&["A=", "D="], below_a),
        (&["A=", "B=", "D="], all),
        (&["A=", "E="], below_a),
        (&["A=", "B=", "E="], all),
        (&["B=", "E=", "A="], &["A", "B", "E"]),
        (&["E=", "A=", "B="], all),
        (&["E=", "B=", "A="], &["A", "B", "E"]),
    ] {
        let u = p.union(parts);
        let names = p.names(u);
        for part in parts {
            assert!(p.classes.is_in(p.value(part), u), "{parts:?}");
        }
        assert!(
            names.iter().all(|n| original.contains(n)),
            "{parts:?}: {names:?}"
        );
        let late = p.classes.union(u, Value::of(kind::SENTINEL));
        assert_eq!(late, u.with(kind::SENTINEL));
    }
    // `union_type_test.dart`.
    assert_eq!(p.union(&["A=", "B="]), p.union(&["B=", "A="]));
}

/// `type_mask_disjoint_test.dart`.
#[test]
fn disjoint_values() {
    let p = Program::new(&[
        ("A", "Object", &[]),
        ("B", "A", &[]),
        ("C", "A", &[]),
        ("D", "Object", &["A"]),
        ("E", "Object", &[]),
        ("F", "E", &[]),
        ("G", "Object", &["E"]),
        ("H", "Object", &[]),
        ("I", "Object", &["H"]),
        ("J", "D", &["I"]),
        ("K", "Object", &[]),
        ("M", "K", &["A"]),
        ("N", "H", &["I"]),
    ]);
    for (a, b, disjoint) in [
        ("-", "-", true),
        ("-", "?", true),
        ("?", "?", false),
        ("A=", "A=", false),
        ("A=", "B=", true),
        ("A=", "E=", true),
        ("A?=", "E?=", false),
        ("M=", "K=", true),
        ("M=", "A=", true),
        ("A=", "A<", false),
        ("B=", "A<", false),
        ("A=", "B<", true),
        ("A=", "E<", true),
        ("A?=", "E<", true),
        ("A?=", "E?<", false),
        ("M=", "K<", false),
        ("M=", "A<", true),
        ("A=", "A*", false),
        ("B=", "A*", false),
        ("A=", "B*", true),
        ("A=", "E*", true),
        ("A=", "I*", true),
        ("J=", "H*", false),
        ("M=", "K*", false),
        ("M=", "A*", false),
        ("A<", "A<", false),
        ("A<", "B<", false),
        ("A<", "E<", true),
        ("A<", "H<", true),
        ("D<", "I<", true),
        ("H<", "I*", false),
        ("A<", "A*", false),
        ("A<", "B*", false),
        ("A<", "E*", true),
        ("A<", "H*", true),
        ("D<", "I*", false),
        ("A*", "A*", false),
        ("A*", "B*", false),
        ("A*", "E*", true),
        ("A*", "H*", false),
        ("D*", "I*", false),
        ("B= C=", "A=", true),
        ("B= C=", "A?=", true),
        ("B= C?=", "A?=", false),
        ("B= C=", "A<", false),
        ("B= C=", "B=", false),
        ("A< E<", "C=", false),
        ("A< E<", "F=", false),
        ("A= E=", "C= F=", true),
        ("A= E=", "A= F=", false),
        ("B= E=", "A< F=", false),
        ("A< E<", "C= F=", false),
    ] {
        let of = |t: &str| p.union(&t.split(' ').collect::<Vec<_>>());
        let (x, y) = (of(a), of(b));
        for (x, y) in [(x, y), (y, x)] {
            assert_eq!(p.classes.disjoint(x, y), disjoint, "{a} {b}");
            assert_eq!(p.classes.intersection(x, y).is_empty(), disjoint, "{a} {b}");
        }
    }
}

/// `null_flat_type_mask_test.dart` and `testStringSubtypes` of
/// `type_mask2_test.dart`: the values of the kinds are not objects.
#[test]
fn classes_of_kinds_have_no_objects() {
    let p = Program::new(&[]);
    for cone in ["=", "<", "*"] {
        assert!(p.value(&format!("Null{cone}")).is_empty());
        assert!(p.value(&format!("String{cone}")).is_empty());
    }
    assert_eq!(p.classes.instances(p.class("Null")), Value::NULL);
    assert_eq!(p.classes.instances(p.class("String")), Value::STRING);
}
