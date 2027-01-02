//! Without flattening (`DARTFORGE_JSPROD_FLATTEN=0`) the runtime's helpers
//! stay `dart.x` properties and property renaming renames some of them
//! (`dart.tbind`, the tear-off of a method whose name has one type). The
//! name *strings* of tear-offs and of late fields are renamed before the
//! callees are, so a private method torn off still finds its property (the
//! names below are unusual so that no other method shares them). Both
//! settings match the VM, and so does the program over `dart_sdk.js`
//! (`--sdk-ddc`), which has no `dart.tbind` (JS394).

use std::process::Command;

const PROGRAM: &str = r#"
class Ticker<T> {
  int count = 0;
  late int _last;
  late final String _label = 'ticker $T';

  void _pulseQ7() {
    count++;
    _last = count;
  }

  void tick() => _pulseQ7();
  void Function() get callback => _pulseQ7;
  void Function() get publicCallback => tick;
  String describe() => '$_label $_last';
}

void main() {
  final t = Ticker<int>();
  final f = t.callback;
  f();
  final g = t.publicCallback;
  g();
  final h = t.tick;
  h();
  print(t.count);
  print(t.describe());
}
"#;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn tear_offs_and_late_fields_without_flattening() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-flatten-off-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("flatten_off.dart");
    std::fs::write(&source, PROGRAM).unwrap();
    let vm = Command::new("dart")
        .arg("run")
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        vm.status.success(),
        "{}",
        String::from_utf8_lossy(&vm.stderr)
    );
    let expected = String::from_utf8(vm.stdout).unwrap().replace("\r\n", "\n");
    for (switch, sdk) in [("1", "--own-sdk"), ("0", "--own-sdk"), ("1", "--sdk-ddc")] {
        let artifact = directory.join(format!("flatten{switch}{sdk}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .arg(sdk)
            .env("DARTFORGE_JSPROD_FLATTEN", switch)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let run = Command::new("node")
            .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
            .arg(&artifact)
            .output()
            .unwrap();
        assert!(
            run.status.success() && run.stderr.is_empty(),
            "{sdk} DARTFORGE_JSPROD_FLATTEN={switch}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
            expected,
            "{sdk} DARTFORGE_JSPROD_FLATTEN={switch}"
        );
    }
    let _ = std::fs::remove_dir_all(&directory);
}
