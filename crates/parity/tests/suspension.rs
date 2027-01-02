//! A promotion is lost at an `await` or a `yield` of a closure when the member writes the
//! variable: what `dart analyze` 3.14.5 says, whatever the language version of the
//! file, and nothing with an SDK older than 3.13.

use dartforge_parity::analysis::Engine;
use dartforge_parity::filters::AnalysisOptions;
use dartforge_parity::json::JsonRange;
use dartforge_parity::json_diagnostics;
use std::path::Path;

const PROGRAM: &str = "// @dart=3.6
void f(int? x) {
  Future<void> g() async {
    if (x == null) return;
    await null;
    print(x + 1);
  }

  g();
  x = null;
}

void h(Object x) {
  Iterable<int> g() sync* {
    if (x is! String) return;
    yield 1;
    print(x.length);
    if (x is! String) return;
    yield* [2];
    final String s = x;
    print(s);
  }

  print(g());
  x = 1;
}
";

/// Line, column and length.
type Place = (usize, usize, usize);

fn place(range: &JsonRange) -> Place {
    let (start, end) = (range.start, range.end);
    (start.line, start.column, end.offset - start.offset)
}

/// The errors of [`PROGRAM`]: the code, the place, and the places that its messages of
/// context point at.
fn errors(lib: &Path) -> Vec<(String, Place, Vec<Place>)> {
    let temporary = tempfile::tempdir().unwrap();
    let dir = temporary.path().canonicalize().unwrap();
    let file = dir.join("closures.dart");
    std::fs::write(&file, PROGRAM).unwrap();
    let analysis = Engine::new(lib).unwrap().analyze(&dir, &[file], None);
    json_diagnostics(&analysis, &dir, &AnalysisOptions::default(), true)
        .iter()
        .filter(|d| d.severity == "ERROR")
        .map(|d| {
            for c in &d.context_messages {
                assert_eq!(
                    c.message,
                    "Variable 'x' could not be promoted due to an 'await' or 'yield'"
                );
            }
            let context = d.context_messages.iter();
            (
                d.code.clone(),
                place(&d.location.range),
                context.map(|c| place(&c.location.range)).collect(),
            )
        })
        .collect()
}

#[test]
fn a_promotion_ends_at_a_suspension_of_a_closure_in_3_14() {
    let Some(lib) = std::env::var_os("DARTFORGE_SDK_LIB_3_14") else {
        eprintln!("DARTFORGE_SDK_LIB_3_14 not set; test skipped");
        return;
    };
    let expected = [
        (
            "unchecked_use_of_nullable_value",
            (6, 13, 1),
            vec![(5, 5, 10)],
        ),
        ("undefined_getter", (17, 13, 6), vec![]),
        ("invalid_assignment", (20, 22, 1), vec![(19, 5, 11)]),
    ]
    .map(|(code, place, context)| (code.to_string(), place, context));
    assert_eq!(errors(Path::new(&lib)), expected);
}

#[test]
fn an_older_sdk_keeps_the_promotion() {
    use dartforge_elements::{sdk::SdkLayout, sdk_discovery::sdk_version};
    let Some(lib) = SdkLayout::discover() else {
        eprintln!("no SDK; test skipped");
        return;
    };
    if !sdk_version(&lib).is_some_and(|v| v.starts_with("3.6.")) {
        eprintln!("the installed SDK is not 3.6; test skipped");
        return;
    }
    let found = errors(&lib);
    assert!(found.is_empty(), "{found:?}");
}
