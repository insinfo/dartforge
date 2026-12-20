//! `@extend` across modules, and what dart-sass 1.108.2 writes differently.
//! Every expected text is the output of dart-sass 1.108.2 (the port inside the
//! ngx_next compiler).
use std::{
    io,
    path::{Path, PathBuf},
};

use dartforge_sass::{from_path, from_string, DartSassVersion, Fs, Options};

const MODERN: [DartSassVersion; 3] = [
    DartSassVersion::V1_101,
    DartSassVersion::V1_102_0,
    DartSassVersion::V1_108_2,
];

fn compile(source: &str, version: DartSassVersion) -> Result<String, String> {
    let options = Options::default().quiet(true).version(version);
    from_string(source.to_string(), &options).map_err(|e| e.to_string())
}

/// Sheets in memory; the first one is the entry.
#[derive(Debug)]
struct Sheets(&'static [(&'static str, &'static str)]);

impl Sheets {
    fn find(&self, path: &Path) -> Option<&'static str> {
        let found = self.0.iter().find(|(name, _)| Path::new(name) == path);
        found.map(|(_, text)| *text)
    }

    fn compile(&self, version: DartSassVersion) -> Result<String, String> {
        let options = Options::default().quiet(true).version(version).fs(self);
        from_path(PathBuf::from(self.0[0].0), &options).map_err(|e| e.to_string())
    }
}

impl Fs for Sheets {
    fn is_dir(&self, _: &Path) -> bool {
        false
    }

    fn is_file(&self, path: &Path) -> bool {
        self.find(path).is_some()
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.find(path)
            .map(|text| text.as_bytes().to_vec())
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}

#[test]
fn extends_a_placeholder_of_a_used_module() {
    let sheets = Sheets(&[
        ("main.scss", "@use 'ph';\na { @extend %ph; }\n"),
        ("_ph.scss", "%ph { color: red; }\n"),
    ]);
    for version in MODERN {
        assert_eq!(
            sheets.compile(version).as_deref(),
            Ok("a {\n  color: red;\n}\n")
        );
    }
}

#[test]
fn a_private_placeholder_is_not_visible_outside_its_module() {
    let sheets = Sheets(&[
        ("main.scss", "@use 'ph';\na { @extend %-ph; }\n"),
        ("_ph.scss", "%-ph { color: red; }\n"),
    ]);
    for version in MODERN {
        let error = sheets.compile(version).unwrap_err();
        assert!(
            error.contains("The target selector was not found."),
            "{error}"
        );
    }
}

#[test]
fn an_extend_without_a_target_is_an_error() {
    for version in MODERN {
        let error = compile("a { @extend .missing; }", version).unwrap_err();
        assert!(
            error.contains("The target selector was not found."),
            "{error}"
        );
        assert_eq!(
            compile("a { @extend .missing !optional; b: c }", version).as_deref(),
            Ok("a {\n  b: c;\n}\n")
        );
    }
}

#[test]
fn negative_zero_is_written_only_by_1_108() {
    let source = "a { b: -0.0; c: 0 * -1px; }";
    assert_eq!(
        compile(source, DartSassVersion::V1_108_2).as_deref(),
        Ok("a {\n  b: -0;\n  c: -0px;\n}\n")
    );
    assert_eq!(
        compile(source, DartSassVersion::V1_102_0).as_deref(),
        Ok("a {\n  b: 0;\n  c: 0px;\n}\n")
    );
    // Rounding goes through an integer, which has no negative zero.
    assert_eq!(
        compile(
            "@use 'sass:math';\na { b: math.round(-0.2); }",
            DartSassVersion::V1_108_2
        )
        .as_deref(),
        Ok("a {\n  b: 0;\n}\n")
    );
}

#[test]
fn raw_values_keep_their_quotes() {
    for version in MODERN {
        assert_eq!(
            compile("a { filter: progid:X.Y(a='b', c=\"d\"); --e:; }", version).as_deref(),
            Ok("a {\n  filter: progid:X.Y(a='b', c=\"d\");\n  --e:;\n}\n")
        );
    }
}

#[test]
fn a_plain_css_function_is_copied() {
    for version in MODERN {
        assert_eq!(
            compile("@function --f(--x) { result: var(--x); }", version).as_deref(),
            Ok("@function --f(--x) {\n  result: var(--x);\n}\n")
        );
    }
}

#[test]
fn a_slash_after_a_function_divides() {
    let source = "@function f() { @return 10px; }\na { b: f()/2; c: 10px/2; }";
    for version in MODERN {
        assert_eq!(
            compile(source, version).as_deref(),
            Ok("a {\n  b: 5px;\n  c: 10px/2;\n}\n")
        );
    }
}

#[test]
fn a_nested_font_face_goes_to_the_root() {
    for version in MODERN {
        assert_eq!(
            compile("a { @font-face { font-family: x; } }", version).as_deref(),
            Ok("@font-face {\n  font-family: x;\n}\n")
        );
    }
}
