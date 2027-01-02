import re
W='/Volumes/DISK/MyRustProjects/dartforge/target/tmp-fuzz/'; T=W+'base5/t246/'
d=open(W+'json.diff',encoding='utf-8').read().split('diff --git')[1]
src='\n'.join(l[1:] for l in d.split('\n') if l.startswith('+') and not l.startswith('+++'))+'\n'
# the tests and the casts, without the index of a dynamic value
a=src.index('class ByInt {'); b=src.index('class ByAny {'); src=src[:a]+src[b:]
a=src.index('class ByOptional {'); b=src.index('String attempt('); src=src[:a]+'''class Own extends MapBase<String, Object?> {
  @override
  Object? operator [](Object? key) => key;
  @override
  void operator []=(String key, Object? value) {}
  @override
  Iterable<String> get keys => const ['own'];
  @override
  Object? remove(Object? key) => null;
  @override
  void clear() {}
}

'''+src[b:]
src=src.replace('Object? read(dynamic value, dynamic key) => value[key];\n\n','')
a=src.index("  print(json['id'] + json['tags'].length);"); b=src.index('  final values = <Object?>['); src=src[:a]+src[b:]
src=src.replace('''// What a `fromJson` does with values whose type is not known: index and key of
// a `dynamic`, tests and casts.
''','''// What a `fromJson` does with values whose type is not known: each value in each test
// and each cast (JS246).
''')
src=src.replace("    ByAny(),\n","    ByAny(),\n    Own(),\n").replace("      v is Map<String, int>,\n","      v is Map<String, int>,\n      v is Map<Object?, Object?>,\n")
src=src.replace("      attempt(() => (v as List?)?.length),\n","      attempt(() => (v as List).length),\n      attempt(() => (v as List?)?.length),\n      attempt(() => (v as List<Object?>).cast<Object?>().length),\n")
open(T+'corpus/js/1317_tests_and_casts_of_values_of_a_json.dart','w',encoding='utf-8').write(src)
open(T+'crates/emit_js_production/tests/tests_by_prototype.rs','w',encoding='utf-8').write(r'''//! `x is Map` is one `instanceof` where one class is above every map that the program
//! creates, and the test of the runtime where a map only implements the type (JS246).

use std::path::Path;
use std::process::Command;

#[path = "support/dart2js.rs"]
mod dart2js;

const TESTS: &str = r"
String kinds(Object? v) => [
      v is Map,
      v is Map<Object?, Object?>,
      v is Map<String, dynamic>,
      v is Map<String, int>,
      v is Map?,
      v is MapBase,
      v is Iterable,
    ].map((b) => b ? '1' : '0').join();

@pragma('dart2js:never-inline')
bool isMap(Object? v) => v is Map;

void show(List<Object?> others) {
  final values = [
    jsonDecode('{\"a\": [1]}'), {1: 2}, <String, int>{}, const {'a': 1}, HashMap<int, int>(),
    SplayTreeMap<int, int>(), Map<Object?, int>.identity(), {1: 2}.cast<num, num>(),
    null, 1, 1.5, 'a', true, [1], {1}, main, (1, 2), #a, Object(), ...others,
  ];
  for (final v in values) {
    print('${kinds(v)} ${isMap(v)}');
  }
}
";

/// The name, the program after the imports, and whether the prototype answers.
const PROGRAMS: [(&str, &str, bool); 4] = [
    ("plain", "void main() => show([]);", true),
    (
        "below",
        "class Below<K, V> extends MapBase<K, V> {
  @override
  V? operator [](Object? key) => null;
  @override
  void operator []=(K key, V value) {}
  @override
  Iterable<K> get keys => const [];
  @override
  V? remove(Object? key) => null;
  @override
  void clear() {}
}
void main() => show([Below<String, int>()]);",
        true,
    ),
    (
        "mixed",
        "class Mixed with MapBase<String, int> {
  @override
  int? operator [](Object? key) => null;
  @override
  void operator []=(String key, int value) {}
  @override
  Iterable<String> get keys => const [];
  @override
  int? remove(Object? key) => null;
  @override
  void clear() {}
}
void main() => show([Mixed()]);",
        false,
    ),
    (
        "view",
        "void main() => show([UnmodifiableMapView({'a': 1})]);",
        false,
    ),
];

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_map_is_found_by_its_prototype_where_every_map_has_one() {
    let directory =
        std::env::temp_dir().join(format!("dartforge-by-prototype-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    for (name, main, by_prototype) in PROGRAMS {
        let source = directory.join(format!("{name}.dart"));
        let imports = "import 'dart:collection';\nimport 'dart:convert';\n";
        std::fs::write(&source, format!("{imports}{TESTS}\n{main}\n")).unwrap();
        let expected = dart2js::printed(&source);
        for level in ["-O1", "-O2", "-O3", "-O4"] {
            for ssa in ["0", "1"] {
                let text = compile(&source, level, ssa);
                let artifact = directory.join("out.js");
                std::fs::write(&artifact, &text).unwrap();
                if level == "-O1" {
                    let start = text.find("function isMap(").expect("isMap");
                    let body = &text[start..];
                    let body = &body[..body.find("\n}").unwrap_or(body.len())];
                    assert_eq!(
                        body.contains("instanceof collection.MapBase"),
                        by_prototype,
                        "{name} ssa={ssa}: {body}"
                    );
                }
                assert_eq!(run(&artifact), expected, "{name} {level} ssa={ssa}");
            }
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

fn compile(source: &Path, level: &str, ssa: &str) -> String {
    let artifact = source.with_extension("js");
    let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
    command.arg(source).arg("-o").arg(&artifact).arg(level);
    if level == "-O1" {
        command.arg("--no-minify");
    }
    let result = command.env("DARTFORGE_JSPROD_SSA", ssa).output().unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    std::fs::read_to_string(&artifact).unwrap()
}

fn run(artifact: &Path) -> String {
    let result = Command::new("node")
        .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
        .arg(artifact)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}
''')
def sub(f,a,b):
    p=T+f; t=open(p,encoding='utf-8').read(); assert t.count(a)==1,(f,t.count(a),a[:80]); open(p,'w',encoding='utf-8').write(t.replace(a,b))
sub('crates/emit_js_production/tests/conversions_in_accessors.rs','''                        called || body.contains("[_as]("),
''','''                        called || body.contains("[_as](") || body.contains("dart_rti._as"),
''')
sub('crates/emit_js_production/tests/production_forms.rs','''    "DARTFORGE_JSPROD_INSTANCEOF",
''','''    "DARTFORGE_JSPROD_INSTANCEOF",
    "DARTFORGE_JSPROD_PRIMITIVE_CASTS",
''')
V='docs/JS-PRODUCAO-VELOCIDADE.md'
sub(V,'''| `x is C`, `C` classe do programa sem parâmetros de tipo cujos subtipos são todos subclasses por `extends` (ninguém a implementa, mistura ou usa em `on`) → `x instanceof C` | `emit_js/src/ctx.rs` (`nominal_class`), `body.rs` | `DARTFORGE_JSPROD_INSTANCEOF` |
''','''| `x is C`, `C` classe do programa sem parâmetros de tipo cujos subtipos são todos subclasses por `extends` (ninguém a implementa, mistura ou usa em `on`) → `x instanceof C` | `emit_js/src/ctx.rs` (`nominal_class`), `body.rs` | `DARTFORGE_JSPROD_INSTANCEOF` |
| `x is C` com outra classe, também do SDK, ou com argumentos que aceitam tudo (`is Map`) → `x instanceof S`, com `S` a classe mais baixa que está, por `extends`, acima de todo `C` que o programa cria, se `S` é um `C` (JS246). Não num programa que cria um `C` que só implementa o tipo | `emit_js/src/ctx.rs` (`class_of_every_instance`), `body.rs` | `DARTFORGE_JSPROD_INSTANCEOF` |
| `x as int`, `num`, `double`, `String`, `bool` e `List`, com e sem `?` → a função do tipo em `dart:_rti` (`_asInt(x)`), e não a do objeto do tipo (JS246) | `emit_js/src/body.rs` (`check_function`) | `DARTFORGE_JSPROD_PRIMITIVE_CASTS` |
''')
