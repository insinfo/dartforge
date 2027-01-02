//! `@JS` on a constructor of an extension type (FE84): what `dart analyze` 3.14.5
//! says of each program, as line, column and length in UTF-16; and nothing with an
//! older SDK.

use dartforge_diagnostics::codes::compile_time_error::JS_INTEROP_EXTENSION_CONSTRUCTOR_JS_ANNOTATION_HAS_NO_EFFECT as CODE;
use dartforge_parity::analysis::{Engine, key};
use dartforge_parity::filters::AnalysisOptions;
use dartforge_parity::json_diagnostics;
use std::collections::BTreeMap;
use std::path::Path;

type Place = (usize, usize, usize);

/// A file name, its text and the errors of Dart 3.14.5.
const PROGRAMS: &[(&str, &str, &[Place])] = &[
    (
        "alias.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef Rename = JS;
extension type V(JSObject _) {
  @Rename('x')
  external V.named();
}
"#,
        &[(5, 4, 6)],
    ),
    (
        "alias2.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef A = B;
typedef B = js.JS;
extension type V(JSObject _) {
  @A('x')
  external V.named();
}
extension type W(JSObject _) {
  @A.new('x')
  external W.named();
}
"#,
        &[(6, 4, 1), (10, 4, 5)],
    ),
    (
        "annot.dart",
        r#"import 'dart:js_interop';
import 'dart:_js_annotations' as ja;
extension type V(JSObject _) {
  @ja.JS()
  external V.named();
}
"#,
        &[(4, 4, 5)],
    ),
    (
        "any.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSAny? _) {
  @JS()
  external V.named();
}
"#,
        &[(4, 4, 2)],
    ),
    (
        "bare.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS
  external V.named();
}
"#,
        &[(4, 4, 2)],
    ),
    (
        "barenew.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS.new
  external V.named();
}
"#,
        &[(4, 4, 6)],
    ),
    (
        "barepref.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @js.JS
  external V.named();
}
"#,
        &[(4, 4, 5)],
    ),
    (
        "box.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type Box<T>(T _) {}
extension type V(Box<JSObject> _) {
  @JS()
  external V.named();
}
"#,
        &[],
    ),
    (
        "const.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
const r = JS('x');
extension type V(JSObject _) {
  @r
  external V.named();
}
"#,
        &[],
    ),
    (
        "cyc.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type A(B _) {
  @JS()
  external A.named();
}
extension type B(A _) {}
"#,
        &[],
    ),
    (
        "cycarg.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type Box<T>(JSObject _) {}
extension type A(Box<A> _) {
  @JS()
  external A.named();
}
"#,
        &[],
    ),
    (
        "cycvia.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type C(A _) {
  @JS()
  external C.named();
}
extension type A(B _) {
  @JS()
  external A.named();
}
extension type B(A _) {}
"#,
        &[],
    ),
    (
        "fact.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS()
  external factory V.named();
}
"#,
        &[(4, 4, 2)],
    ),
    (
        "int.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(int _) {
  @JS()
  external V.named();
}
"#,
        &[],
    ),
    (
        "min.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS('renamed')
  external V.named();
}
"#,
        &[(4, 4, 2)],
    ),
    (
        "new.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS.new('x')
  external V.named();
}
"#,
        &[(4, 4, 6)],
    ),
    (
        "null.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject? _) {
  @JS()
  external V.named();
}
"#,
        &[(4, 4, 2)],
    ),
    (
        "old.dart",
        r#"// @dart=3.5
import 'dart:js_interop';
extension type V(JSObject _) {
  @JS()
  external V.named();
}
"#,
        &[(4, 4, 2)],
    ),
    (
        "part1.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
part 'part2.dart';
"#,
        &[],
    ),
    (
        "part2.dart",
        r#"part of 'part1.dart';
extension type V(JSObject _) {
  @JS()
  external V.named();
}
"#,
        &[(3, 4, 2)],
    ),
    (
        "pnew.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @js.JS.new('x')
  external V.named();
}
"#,
        &[(4, 4, 5)],
    ),
    (
        "pref.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @js.JS('x')
  external V.named();
}
"#,
        &[(4, 4, 5)],
    ),
    (
        "q1.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef R = JS;
extension type V(JSObject _) {
  @R
  external V.named();
}
"#,
        &[],
    ),
    (
        "q10.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS()
  external V.named();
  external void JS();
}
"#,
        &[],
    ),
    (
        "q12.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(Undefined<JSObject> _) {
  @JS()
  external V.named();
}
extension type V3(js.JSArray<JSObject> _) {
  @JS()
  external V3.named();
}
extension type V4(JSObject _) implements Nope {
  @JS()
  external V4.named();
}
"#,
        &[(8, 4, 2), (12, 4, 2)],
    ),
    (
        "q2.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef R = JS;
extension type V(JSObject _) {
  @R.new
  external V.named();
}
"#,
        &[(5, 4, 5)],
    ),
    (
        "q3.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef R = JS?;
extension type V(JSObject _) {
  @R()
  external V.named();
}
"#,
        &[(5, 4, 1)],
    ),
    (
        "q4.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef R<T> = JS;
extension type V(JSObject _) {
  @R<int>()
  external V.named();
}
"#,
        &[(5, 4, 1)],
    ),
    (
        "q5.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef R<T> = T;
extension type V(JSObject _) {
  @R<JS>()
  external V.named();
}
"#,
        &[],
    ),
    (
        "q6.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef R<JS> = JS;
extension type V(JSObject _) {
  @R<int>()
  external V.named();
}
"#,
        &[],
    ),
    (
        "q7.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef R = R2;
typedef R2 = R;
extension type V(JSObject _) {
  @R()
  external V.named();
}
"#,
        &[],
    ),
    (
        "q8.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
class C<T> { const C(); }
extension type V(JSObject _) {
  @C<int>()
  external V.named();
}
extension type W(JSObject _) {
  @JS.named()
  external W.named();
}
extension type X(JSObject _) {
  @js.JS.named()
  external X.named();
}
"#,
        &[],
    ),
    (
        "q9.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS()
  external V.named();
  void JS() {}
}
extension type W<JS>(JSObject _) {
  @JS()
  external W.named();
}
"#,
        &[],
    ),
    (
        "scope.dart",
        r#"import 'dart:js_interop' hide JS;
class JS { const JS([String? a]); }
extension type V(JSObject _) {
  @JS()
  external V.named();
}
"#,
        &[],
    ),
    (
        "shadow.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS()
  external V.named();
  static const JS = 1;
}
"#,
        &[],
    ),
    (
        "tdef.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
typedef J = JSObject;
extension type V(J _) {
  @JS()
  external V.named();
}
"#,
        &[(5, 4, 2)],
    ),
    (
        "tvar.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V<T extends JSObject>(T _) {
  @JS()
  external V.named();
}
"#,
        &[],
    ),
    (
        "two.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS()
  @JS('b')
  external V.named();
}
"#,
        &[(4, 4, 2), (5, 4, 2)],
    ),
    (
        "undef.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(Undefined _) {
  @JS()
  external V.named();
}
"#,
        &[],
    ),
    (
        "unnamed.dart",
        r#"import 'dart:js_interop';
import 'dart:js_interop' as js;
extension type V(JSObject _) {
  @JS()
  external V.named({int a});
}
"#,
        &[(4, 4, 2)],
    ),
    (
        "my.dart",
        r#"class JS { const JS([String? a]); }
"#,
        &[],
    ),
    (
        "r1.dart",
        r#"import 'dart:js_interop';
import 'my.dart';
extension type V(JSObject _) {
  @JS()
  external V.named();
}
"#,
        &[],
    ),
    (
        "r2.dart",
        r#"import 'dart:js_interop';
extension type V(JSObject _) {
  @deprecated
  @JS(1 + 'a')
  external V.named();
  @JS<int>()
  external V.b();
}
extension type const W._(JSObject _) {
  @JS()
  external factory W();
  @JS()
  factory W.a() => throw 0;
  @JS()
  external static W make();
}
"#,
        &[(4, 4, 2), (6, 4, 2), (10, 4, 2)],
    ),
    (
        "accent.dart",
        r#"import 'dart:js_interop';

extension type V(JSObject _) {
  /* é 😀 */ @JS('x') external V.named();
}
"#,
        &[(4, 15, 2)],
    ),
    (
        "comment.dart",
        r#"import 'dart:js_interop';

extension type V(JSObject _) {
  @JS /* a */ . /* b */ new('x')
  external V.named();
}
"#,
        &[(4, 4, 24)],
    ),
    (
        "gennew.dart",
        r#"import 'dart:js_interop';

typedef R<T> = JS;

extension type V(JSObject _) {
  @R<int>.new('renamed')
  external V.named();
  @R.new('b')
  external V.other();
}
"#,
        &[(6, 4, 1), (8, 4, 5)],
    ),
    (
        "gennewpref.dart",
        r#"import 'dart:js_interop';
import 'gennew.dart' as p;

extension type V(JSObject _) {
  @p.R<int>.new('renamed')
  external V.named();
}
"#,
        &[(5, 4, 3)],
    ),
    (
        "idalias.dart",
        r#"import 'dart:js_interop';

typedef Id<T> = T;
typedef Rename = Id<JS>;
typedef Rename2<T> = Id<Id<JS>>;

extension type V(JSObject _) {
  @Rename('renamed')
  external V.named();
  @Rename2<int>('renamed')
  external V.other();
  @Rename.new('c')
  external V.third();
}
"#,
        &[(8, 4, 6), (10, 4, 7), (12, 4, 10)],
    ),
    (
        "shadowtype.dart",
        r#"import 'dart:js_interop';

typedef Same = JS;

extension type V<Same>(JSObject _) {
  @Same('x')
  external V.named();
}
"#,
        &[],
    ),
];

/// The programs of the analyzer's own test of the rule, in `corpus/diagnostics`.
const CORPUS: &[(&str, &[Place])] = &[
    ("JsInteropExtensionConstructorJsAnnotati_09c62e9f.dart", &[]),
    ("JsInteropExtensionConstructorJsAnnotati_0c8a1f08.dart", &[]),
    (
        "JsInteropExtensionConstructorJsAnnotati_240402b7.dart",
        &[(4, 4, 5)],
    ),
    (
        "JsInteropExtensionConstructorJsAnnotati_3e1af0c7.dart",
        &[(6, 4, 2)],
    ),
    ("JsInteropExtensionConstructorJsAnnotati_4fe21ebd.dart", &[]),
    (
        "JsInteropExtensionConstructorJsAnnotati_65ac95b0.dart",
        &[(4, 4, 2)],
    ),
    (
        "JsInteropExtensionConstructorJsAnnotati_6bbe650e.dart",
        &[(4, 4, 2)],
    ),
    ("JsInteropExtensionConstructorJsAnnotati_82c17cab.dart", &[]),
    (
        "JsInteropExtensionConstructorJsAnnotati_b279dc24.dart",
        &[(4, 4, 2)],
    ),
    ("JsInteropExtensionConstructorJsAnnotati_bca33141.dart", &[]),
    ("JsInteropExtensionConstructorJsAnnotati_ebf80180.dart", &[]),
];

/// The errors of each file as `dartforge analyze` publishes them, and the expected.
fn analyze(lib: &Path) -> [BTreeMap<String, Vec<Place>>; 2] {
    let temporary = tempfile::tempdir().unwrap();
    let dir = temporary.path().canonicalize().unwrap();
    let info = CODE.info();
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/diagnostics/analyzer")
        .join(info.name);
    let mut expected = BTreeMap::new();
    for (name, text, places) in PROGRAMS {
        std::fs::write(dir.join(name), text).unwrap();
        expected.insert(name.to_string(), places.to_vec());
    }
    for (name, places) in CORPUS {
        std::fs::copy(corpus.join(name), dir.join(name)).unwrap();
        expected.insert(name.to_string(), places.to_vec());
    }
    assert_eq!(expected.len(), PROGRAMS.len() + CORPUS.len());
    let paths: Vec<_> = expected.keys().map(|name| dir.join(name)).collect();
    let analysis = Engine::new(lib).unwrap().analyze(&dir, &paths, None);
    // Each of them, the part included, was analyzed.
    assert!(paths.iter().all(|p| analysis.files.contains_key(&key(p))));
    let mut found: BTreeMap<String, Vec<Place>> = expected
        .keys()
        .map(|name| (name.clone(), Vec::new()))
        .collect();
    for d in json_diagnostics(&analysis, &dir, &AnalysisOptions::default(), true) {
        if d.code != info.name {
            continue;
        }
        assert_eq!(
            (d.severity.as_str(), d.error_type.as_str()),
            ("ERROR", "COMPILE_TIME_ERROR")
        );
        assert_eq!(d.problem_message, info.message);
        assert_eq!(d.correction_message.as_deref(), info.correction);
        let (start, end) = (d.location.range.start, d.location.range.end);
        let file = Path::new(&d.location.file).file_name().unwrap();
        (found.get_mut(file.to_str().unwrap()).unwrap()).push((
            start.line,
            start.column,
            end.offset - start.offset,
        ));
    }
    found.values_mut().for_each(|places| places.sort_unstable());
    [found, expected]
}

#[test]
fn a_useless_js_annotation_is_an_error_in_3_14() {
    let Some(lib) = std::env::var_os("DARTFORGE_SDK_LIB_3_14") else {
        eprintln!("DARTFORGE_SDK_LIB_3_14 not set; test skipped");
        return;
    };
    let [found, expected] = analyze(Path::new(&lib));
    assert_eq!(found, expected);
}

#[test]
fn an_older_sdk_does_not_have_the_error() {
    use dartforge_elements::{sdk::SdkLayout, sdk_discovery::sdk_version};
    let Some(lib) = SdkLayout::discover() else {
        eprintln!("no SDK; test skipped");
        return;
    };
    if !sdk_version(&lib).is_some_and(|v| v.starts_with("3.6.")) {
        eprintln!("the installed SDK is not 3.6; test skipped");
        return;
    }
    let [found, _] = analyze(&lib);
    assert!(found.values().all(Vec::is_empty), "{found:?}");
}
