//! The arguments of a supertype written through a `typedef` are those of the
//! alias's expansion, not the written ones (N315): `value` of `Box<T>`, seen
//! from `C1 extends L<int>` with `typedef L<X> = Box<List<X>>`, is a
//! `List<int>`, as the analyzer tells the official compiler. Each class below
//! is one shape: an alias of an alias, a raw alias with a bound, a prefix, an
//! alias that ignores its parameter, `_` before and from Dart 3.7, a bound
//! that mentions another parameter, a nullable bound, a body that makes its
//! parameter nullable with a nullable argument (also without an alias), and
//! the parameter of a generic class passed through an alias. Every program here is valid (`dart analyze`
//! 3.14.5 finds no issue).
use dartforge_elements::load::load_lenient;
use dartforge_elements::sdk::SdkLayout;
use dartforge_intern::Interner;
use dartforge_ng_generator::resolution::{Resolution, Resolver};
use std::path::PathBuf;

const ALIASES: &str = "\
class Box<T> {
  T value;
  Box(this.value);
}

typedef L<X> = Box<List<X>>;
typedef L2<Y> = L<Y>;
typedef L3<X extends num> = Box<List<X>>;
typedef K<X> = Box<String>;
typedef F<X, Y extends List<X>> = Box<Y>;
typedef L6<X extends num?> = Box<List<X>>;
typedef N<X> = Box<List<X?>>;

class Caixa<T> {
  List<T?> value;
  Caixa(this.value);
}
";

const OLD: &str = "\
// @dart=3.6
import 'aliases.dart';
import 'aliases.dart' as p;
import 'wildcard.dart';

typedef W<_> = Box<List<_>>;

class C1 extends L<int> {
  C1() : super([]);
}

class C2 extends L2<int> {
  C2() : super([]);
}

class C3 extends L3 {
  C3() : super([]);
}

class C4 extends p.L<int> {
  C4() : super([]);
}

class C5 extends K<int> {
  C5() : super('');
}

class C7 extends W<int> {
  C7() : super([]);
}

class C8 extends F {
  C8() : super([]);
}

class D<T> extends L<T> {
  D() : super([]);
}

class D1 extends D<String> {}

class C6 extends L6 {
  C6() : super([]);
}

class C9 extends N<int?> {
  C9() : super([]);
}

class C10 extends N<int> {
  C10() : super([]);
}

class C11 extends Caixa<int?> {
  C11() : super([]);
}

void main() {
  print([C1(), C2(), C3(), C4(), C5(), C6(), C7(), C8(), C9(), C10(), C11(), D1(), E7()]);
}
";

const WILDCARD: &str = "\
// @dart=3.7
import 'aliases.dart';

class _ {}

typedef W<_> = Box<List<_>>;

class E7 extends W<int> {
  E7() : super([_()]);
}
";

#[test]
fn supertype_arguments_come_from_the_expansion_of_the_alias() {
    let sdk_dir =
        SdkLayout::discover().unwrap_or_else(|| PathBuf::from("C:/tools/dartsdk-3.6.2/lib"));
    let Ok(sdk) = SdkLayout::load(&sdk_dir, "dartdevc") else {
        eprintln!("SDK unavailable; the aliases were not checked");
        return;
    };
    let directory = tempfile::tempdir().unwrap();
    // The loader records the files by their canonical path, which that of the
    // temporary directory may not be (a link, a short name on Windows).
    let directory = dartforge_elements::config::canonicalize(directory.path()).unwrap();
    for (name, text) in [
        ("aliases.dart", ALIASES),
        ("main.dart", OLD),
        ("wildcard.dart", WILDCARD),
    ] {
        std::fs::write(directory.join(name), text).unwrap();
    }
    let main = directory.join("main.dart");
    let wildcard = directory.join("wildcard.dart");
    let mut names = Interner::new();
    let (program, diagnostics) = load_lenient(&main, &sdk, None, &mut names);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let resolver = Resolver::new(&program, &names);
    let value =
        |file: &PathBuf, class: &str| resolver.member_type(file, class, "value").map(|(ty, _)| ty);
    for (class, expected) in [
        ("C1", "List<int>"),
        ("C2", "List<int>"),
        ("C3", "List<num>"),
        ("C4", "List<int>"),
        ("C5", "String"),
        ("C7", "List<int>"),
        ("D1", "List<String>"),
        // The `?` of a bound stays (`X extends num?` instantiates to `num?`).
        ("C6", "List<num?>"),
        // `X?` of a nullable argument is `int?`, not `int??`, through an alias
        // and without one.
        ("C9", "List<int?>"),
        ("C10", "List<int?>"),
        ("C11", "List<int?>"),
    ] {
        assert_eq!(value(&main, class).as_deref(), Some(expected), "{class}");
    }
    // Instantiation to bounds of `Y extends List<X>` is not the text of the
    // bound (it is `List<dynamic>`): no answer, rather than a wrong one.
    assert_eq!(value(&main, "C8"), None, "C8");
    // From 3.7 the `_` of the body is the class `_` of the library, whatever
    // the argument.
    let e7 = value(&wildcard, "E7").expect("E7");
    assert!(e7.starts_with("List<_") && e7 != "List<int>", "E7: {e7}");
}

/// Aliases in a cycle are an error (`type_alias_cannot_reference_itself`,
/// "The typedef 'A' has a reference to itself."), but the load and the
/// resolver must end, with no type for the inherited member.
#[test]
fn aliases_in_a_cycle_do_not_hold_the_compiler() {
    let sdk_dir =
        SdkLayout::discover().unwrap_or_else(|| PathBuf::from("C:/tools/dartsdk-3.6.2/lib"));
    let Ok(sdk) = SdkLayout::load(&sdk_dir, "dartdevc") else {
        eprintln!("SDK unavailable; the cycle was not checked");
        return;
    };
    let directory = tempfile::tempdir().unwrap();
    let main = dartforge_elements::config::canonicalize(directory.path())
        .unwrap()
        .join("cycle.dart");
    std::fs::write(
        &main,
        "\
class Box<T> {
  T value;
  Box(this.value);
}

typedef A<X> = B<X>;
typedef B<X> = A<X>;
typedef Grow<X> = Grow<List<X>>;

class C extends A<int> {
  C() : super(0);
}

class G extends Grow<int> {
  G() : super(0);
}

void main() {
  print([C(), G()]);
}
",
    )
    .unwrap();
    let mut names = Interner::new();
    let (program, _) = load_lenient(&main, &sdk, None, &mut names);
    let resolver = Resolver::new(&program, &names);
    assert!(resolver.library(&main).is_some());
    for class in ["C", "G"] {
        assert_eq!(
            resolver
                .member_type(&main, class, "value")
                .map(|(ty, _)| ty),
            None,
            "{class}"
        );
    }
}
