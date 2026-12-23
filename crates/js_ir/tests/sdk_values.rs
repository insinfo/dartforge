//! The values of the SDK's classes: what a declared type admits, and the rules
//! of `type_combination_test.dart` of `dart2js` against the union and the
//! intersection of [`Value`].

mod common;

use dartforge_js_ir::declared::DeclaredTypes;
use dartforge_js_ir::value::{Classes, Value, kind};

/// The program of `type_combination_test.dart:795-807`, with what JavaScript and
/// a library of the program may bring.
const PROGRAM: &str = r#"
import 'dart:collection';
import 'dart:typed_data';
import 'dart:js_interop' as js;
import 'dart:js_util';

class AList<E> extends ListBase<E> {
  noSuchMethod(_) {}
}
class Jet implements Comparable<Jet>, Pattern, Function {
  noSuchMethod(_) {}
}
class Callable { void call() {} }
class A {}
class B extends A {}
class C implements A {}
// Declared `@JS()` by the test itself.
class Interop {}
class InteropChild extends Interop {}
class FakeInterop implements Interop {}
extension type Id(int value) {}
extension type Wrapped<T>(T value) {}

Object object = 0;
Object? objectOrNull;
dynamic anything;
void nothing;
int i = 0;
int? iOrNull;
double d = 0;
num n = 0;
bool b = false;
String s = '';
Null nul;
Comparable comparable = 0;
Comparable<int> comparableInt = 0;
Pattern pattern = '';
Iterable iterable = [];
Iterable<int> iterableInt = [];
List list = [];
Function function = main;
void Function() functionType = main;
Record record = ();
(int, String) pair = (0, '');
Type type = int;
Map map = {};
A a = A();
A? aOrNull;
Interop interop = Interop();
InteropChild interopChild = InteropChild();
TypedData typedData = Uint8List(0);
Uint8List bytes = Uint8List(0);
js.JSObject jsObject = js.JSObject();
js.JSFunction jsFunction = main.toJS;
js.JSArray jsArray = [].toJS;
js.JSString jsString = ''.toJS;
js.JSNumber jsNumber = 0.toJS;
js.JSBoolean jsBoolean = false.toJS;
js.JSAny jsAny = 0.toJS;
Id id = Id(0);
Id? idOrNull;
Wrapped<int> wrapped = Wrapped(0);

main() {}
"#;

const LIVE: &[&str] = &[
    "AList",
    "Callable",
    "Jet",
    "A",
    "B",
    "C",
    "FakeInterop",
    "LinkedMap",
    "IdentityMap",
    "JSSyntaxRegExp",
    "PlainJavaScriptObject",
    "UnknownJavaScriptObject",
    "NativeUint8List",
    "NativeByteData",
    // The instances of a kind are not objects, whatever the caller says.
    "JSArray",
    "JSString",
    "JSNumber",
    "JSNull",
    "Interop",
];

struct Test {
    world: common::World,
    classes: Classes,
}

fn setup() -> Option<Test> {
    let Some(world) = common::world(PROGRAM) else {
        eprintln!("SDK not available in the environment, skipping test.");
        return None;
    };
    let classes = world.classes(LIVE, &["Interop", "InteropChild"]);
    Some(Test { world, classes })
}

impl Test {
    fn names(&self, v: &Value) -> Vec<&str> {
        let mut l: Vec<&str> = self
            .classes
            .classes_of(v)
            .map(|c| {
                self.world
                    .interner
                    .resolve(self.world.program.class(c).name)
            })
            .collect();
        l.sort_unstable();
        l.dedup();
        l
    }
    /// The kinds, the live classes and the precision of a declared type.
    fn declared(&self, variable: &str) -> (u32, Vec<&str>, bool) {
        let types = DeclaredTypes {
            classes: &self.classes,
            table: &self.world.table,
            core: &self.world.core,
            representation: &|c| self.world.representation(c),
        };
        let d = types.of(self.world.variable(variable));
        (d.value.kinds, self.names(&d.value), d.precise)
    }
}

const JS_OBJECTS: [&str; 4] = [
    "NativeByteData",
    "NativeUint8List",
    "PlainJavaScriptObject",
    "UnknownJavaScriptObject",
];

#[test]
fn declared_types_of_the_core_library() {
    let Some(t) = setup() else { return };
    use kind::*;
    let any_object = {
        let mut l: Vec<&str> = t.names(&t.classes.any());
        l.sort_unstable();
        l
    };
    assert_eq!(any_object.len(), 14, "{any_object:?}");
    let check = |variable: &str, kinds: u32, classes: &[&str], precise: bool| {
        let (k, c, p) = t.declared(variable);
        assert_eq!(
            (k, c.as_slice(), p),
            (kinds, classes, precise),
            "{variable}"
        );
    };
    check("object", ANY & !NULL, &any_object, true);
    for top in ["objectOrNull", "anything", "nothing"] {
        check(top, ANY, &any_object, true);
    }
    check("i", INT, &[], true);
    check("iOrNull", INT | NULL, &[], true);
    // Every number is a `double` on the web.
    check("d", NUM, &[], true);
    check("n", NUM, &[], true);
    check("b", BOOL, &[], true);
    check("s", STRING, &[], true);
    check("nul", NULL, &[], true);
    check("comparable", NUM | STRING, &["Jet"], true);
    check("comparableInt", NUM | STRING, &["Jet"], false);
    check("pattern", STRING, &["JSSyntaxRegExp", "Jet"], true);
    let lists = ["AList", "NativeUint8List"];
    check("iterable", ARRAY, &lists, true);
    check("iterableInt", ARRAY, &lists, false);
    check("list", ARRAY, &lists, true);
    check("record", RECORD, &[], true);
    check("pair", RECORD, &[], false);
    check("type", TYPE, &[], true);
    check("map", 0, &["IdentityMap", "LinkedMap"], true);
    check("a", 0, &["A", "B", "C"], true);
    check("aOrNull", NULL, &["A", "B", "C"], true);
}

/// `implements Function` has no meaning since Dart 3.0, but no value may be lost
/// if the program has it; an object with `call` is not a function.
#[test]
fn declared_functions() {
    let Some(t) = setup() else { return };
    for (variable, precise) in [("function", true), ("functionType", false)] {
        let (kinds, classes, p) = t.declared(variable);
        assert_eq!((kinds, p), (kind::FUNCTION, precise), "{variable}");
        assert!(!classes.contains(&"Callable"));
    }
}

#[test]
fn declared_types_of_javascript() {
    let Some(t) = setup() else { return };
    let from_js = kind::ARRAY | kind::FUNCTION;
    // The interop classes are one type; a Dart class may implement one.
    for variable in ["interop", "interopChild"] {
        let (kinds, classes, precise) = t.declared(variable);
        assert_eq!((kinds, precise), (from_js, false), "{variable}");
        for c in JS_OBJECTS {
            assert!(classes.contains(&c), "{variable} {c}");
        }
        assert_eq!(classes.contains(&"FakeInterop"), variable == "interop");
    }
    let (kinds, classes, precise) = t.declared("jsObject");
    assert_eq!((kinds, precise), (from_js, false));
    assert_eq!(classes, JS_OBJECTS);
    for (variable, kinds) in [
        ("jsFunction", kind::FUNCTION),
        ("jsArray", kind::ARRAY),
        ("jsString", kind::STRING),
        ("jsNumber", kind::NUM),
        ("jsBoolean", kind::BOOL),
    ] {
        assert_eq!(t.declared(variable), (kinds, vec![], false), "{variable}");
    }
    let (kinds, _, precise) = t.declared("jsAny");
    assert_eq!((kinds, precise), (kind::ANY & !kind::NULL, false));

    let (kinds, classes, _) = t.declared("typedData");
    assert_eq!(
        (kinds, classes),
        (0, vec!["NativeByteData", "NativeUint8List"])
    );
    let (kinds, classes, _) = t.declared("bytes");
    assert_eq!((kinds, classes), (0, vec!["NativeUint8List"]));

    assert_eq!(t.declared("id"), (kind::INT, vec![], false));
    assert_eq!(
        t.declared("idOrNull"),
        (kind::INT | kind::NULL, vec![], false)
    );
    assert_eq!(t.declared("wrapped").0, kind::ANY);
}

impl Test {
    /// A name of `type_combination_test.dart:808-960`.
    fn operand(&self, name: &str) -> Value {
        if let Some(name) = name.strip_suffix("OrNull") {
            return self.operand(name).with(kind::NULL);
        }
        let of = |class: &str| self.classes.instances(self.world.class(class));
        match name {
            "emptyType" => Value::EMPTY,
            "nullType" => Value::NULL,
            "dynamicType" => self.classes.any(),
            "objectType" => self.classes.any().without(kind::NULL),
            "nonPrimitive1" => of("Map"),
            "nonPrimitive2" => of("Function"),
            "potentialArray" => of("List").with(kind::NULL),
            "potentialString" => of("Pattern").with(kind::NULL),
            "jsInterceptor" => of("Interceptor"),
            "jsInterceptorOrComparable" => of("Comparable"),
            "jsTrustedGetRuntimeType" => of("TrustedGetRuntimeType"),
            "jsArray" | "jsReadableArray" => Value::of(kind::ARRAY),
            "jsMutableArray" => Value::of(kind::GROWABLE_ARRAY | kind::FIXED_ARRAY),
            "jsFixedArray" => Value::of(kind::FIXED_ARRAY),
            "jsExtendableArray" => Value::of(kind::GROWABLE_ARRAY),
            "jsUnmodifiableArray" => Value::of(kind::UNMODIFIABLE_ARRAY),
            "jsIndexable" => of("JSIndexable"),
            "jsString" => Value::STRING,
            "jsBoolean" => Value::BOOL,
            "jsNumber" => Value::NUM,
            "jsInteger" => Value::INT,
            "jsNumNotInt" => Value::of(kind::FRACTION),
            _ => panic!("{name}"),
        }
    }
}

/// Every rule of `dart2js` holds as "no wider than": the kinds make a union
/// exact where the masks flatten to a common superclass.
#[test]
fn type_combinations() {
    let Some(mut t) = setup() else { return };
    // The program of the original has no class that is both a `Pattern` and a
    // `Function`, and no list of the runtime that is not an array.
    let other = ["Jet", "NativeUint8List"];
    let live: Vec<&str> = LIVE
        .iter()
        .copied()
        .filter(|c| !other.contains(c))
        .collect();
    t.classes = t.world.classes(&live, &[]);
    let classes = &t.classes;
    let (mut rules, mut finer) = (0, 0);
    let mut wider = Vec::new();
    for line in include_str!("type_combinations.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split(' ').collect();
        let [a, b, mask] = [1, 2, 3].map(|i| t.operand(words[i]));
        let got = if words[0] == "union" {
            let u = classes.union(a, b);
            assert!(classes.is_in(a, u) && classes.is_in(b, u), "{line}");
            assert_eq!(u, classes.union(b, a), "{line}");
            u
        } else {
            let i = classes.intersection(a, b);
            assert_eq!(i, classes.intersection(b, a), "{line}");
            assert_eq!(i.kinds, a.kinds & b.kinds, "{line}");
            assert!(classes.is_in(i, a) && classes.is_in(i, b), "{line}");
            assert_eq!(i.is_empty(), classes.disjoint(a, b), "{line}");
            for c in t.names(&a) {
                if t.names(&b).contains(&c) {
                    assert!(t.names(&i).contains(&c), "{line}: {c}");
                }
            }
            i
        };
        if !classes.is_in(got, mask) {
            wider.push(format!("{line}: {:#x} {:?}", got.kinds, t.names(&got)));
        }
        rules += 1;
        finer += u32::from(!classes.is_in(mask, got));
    }
    assert!(wider.is_empty(), "{}", wider.join("\n"));
    assert_eq!(rules, 550);
    // Not a requirement of its own: what the kinds gain over the masks.
    assert!(finer > 0);
    println!("{finer} of {rules} rules are finer than the masks");
}
