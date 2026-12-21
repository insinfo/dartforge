//! Trivial accessors inlined where they are called and the repeated reads of
//! a final field of `this` kept in a local (`docs/JS-PRODUCAO-VELOCIDADE.md`
//! §16). The program gives the VM's answers at each level, with the switches
//! and without them, including where the rule must refuse (an override below
//! the receiver's class, `implements` with `noSuchMethod`, a mixin, a
//! receiver with effects, closures, a superclass constructor calling a
//! method).

use std::path::Path;
use std::process::Command;

const SWITCHES: &[&str] = &[
    "DARTFORGE_JSPROD_INLINE_ACCESSORS",
    "DARTFORGE_JSPROD_THIS_FIELDS",
];

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn inlined_accessors_match_the_vm() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/accessor_inline.dart");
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
    let directory = std::env::temp_dir().join(format!(
        "dartforge-accessor_inline-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for (level, switch) in [("-O1", "1"), ("-O2", "1"), ("-O4", "1"), ("-O4", "0")] {
        let artifact = directory.join(format!("out{level}{switch}.js"));
        let mut compile = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
        compile.arg(&source).arg("-o").arg(&artifact).arg(level);
        for s in SWITCHES {
            compile.env(s, switch);
        }
        let result = compile.output().unwrap();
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
            "{level} switches={switch}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
            expected,
            "{level} switches={switch}"
        );
    }
    // The forms are there in the `-O4` text without renaming: a hoisted read
    // of a final field, and no accessor call left where the rule applies.
    let artifact = directory.join("readable.js");
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(&source)
        .arg("-o")
        .arg(&artifact)
        .arg("-O4")
        .env("DARTFORGE_JSPROD_MANGLE", "0")
        .env("DARTFORGE_JSPROD_PROPS", "0")
        .output()
        .unwrap();
    assert!(result.status.success());
    let text = std::fs::read_to_string(&artifact).unwrap();
    // `Counter.bump` reads `this.state` once, calls nothing for the empty
    // `tick` and writes `count` straight into `state.flags`.
    let bump = text.find("bump(").expect("bump");
    let body = &text[bump..bump + text[bump..].find('}').unwrap()];
    assert!(
        !body.contains("tick") && body.contains("=this.state;") && body.contains(".flags="),
        "{body}"
    );
    std::fs::remove_dir_all(directory).unwrap();
}
