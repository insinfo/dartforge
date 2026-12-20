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

#[test]
fn a_conversion_keeps_missing_channels() {
    // The second text is what 1.102 writes.
    for (color, space, modern, before) in [
        (
            "lab(none none none)",
            "lch",
            "lch(none none none)",
            "lch(none 0 none)",
        ),
        (
            "oklch(none none none)",
            "srgb",
            "color(srgb none none none)",
            "color(srgb 0 0 0)",
        ),
        (
            "hwb(10deg none none)",
            "hsl",
            "hsl(10, 0%, 0%)",
            "hsl(10, 100%, 50%)",
        ),
        ("hsl(10deg none none)", "hwb", "red", "black"),
        (
            "lch(10% 20 none)",
            "oklch",
            "oklch(23.0834634055% 0.0614385679 none)",
            "oklch(23.0834634055% 0.0614385679 none)",
        ),
    ] {
        let source = format!("@use 'sass:color';\na {{ b: color.to-space({color}, {space}); }}");
        for (version, expected) in [
            (DartSassVersion::V1_108_2, modern),
            (DartSassVersion::V1_102_0, before),
        ] {
            let css = compile(&source, version).unwrap();
            assert_eq!(css, format!("a {{\n  b: {expected};\n}}\n"), "{color}");
        }
    }
}

#[test]
fn a_comma_may_follow_the_rest_parameters_and_arguments() {
    let source = "@function f($a, $b..., ) { @return $b; }\na { b: f(1, 2); }";
    assert_eq!(
        compile(source, DartSassVersion::V1_108_2).as_deref(),
        Ok("a {\n  b: 2;\n}\n")
    );
    let source = "@mixin m($a, $b: 1) { c: $a $b; }\na { @include m((1,)..., (b: 2)..., ); }";
    assert_eq!(
        compile(source, DartSassVersion::V1_108_2).as_deref(),
        Ok("a {\n  c: 1 2;\n}\n")
    );
    for (source, message) in [
        (
            "@function f($a, $a...) { @return 1; }",
            "Duplicate parameter.",
        ),
        ("@function type() { @return 1; }", "This name is reserved"),
        (
            "@function -x-element() { @return 1; }",
            "Invalid function name.",
        ),
    ] {
        let error = compile(source, DartSassVersion::V1_108_2).unwrap_err();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn a_shadow_host_unifies_only_with_what_can_match_it() {
    let unify = |a: &str, b: &str| {
        let source =
            format!("@use 'sass:selector';\na {{ b: selector.unify('{a}', '{b}') or none; }}");
        compile(&source, DartSassVersion::V1_108_2).unwrap()
    };
    for (a, b, expected) in [
        (":host", ".c", "none"),
        (":host", "*", "none"),
        (":host", ":is(.c)", ":is(.c):host"),
        (":host .c", ".d .e", ":host .d .c.e"),
        (":scope .c", ".d .e", ":scope .d .c.e"),
        (".c + .d", ".e ~ .f", ".e ~ .c + .d.f, .e.c + .d.f"),
    ] {
        assert_eq!(
            unify(a, b),
            format!("a {{\n  b: {expected};\n}}\n"),
            "{a} {b}"
        );
    }
}

#[test]
fn an_invalid_sheet_is_an_error_and_not_a_panic() {
    for (sheets, message) in [
        (
            Sheets(&[("main.sass", "@import \"a\"\n  b\n")]),
            "Nothing may be indented",
        ),
        (
            Sheets(&[("main.sass", "\n  a\n")]),
            "Indenting at the beginning of the document is illegal.",
        ),
        (
            Sheets(&[(
                "main.scss",
                "@use 'sass:selector';\na { b: selector.replace('&', 'c', 'd'); }",
            )]),
            "Parent selectors aren't allowed here.",
        ),
        (
            Sheets(&[(
                "main.scss",
                "@use 'sass:selector';\na { b: selector.extend('.c', '>', '.a'); }",
            )]),
            "Can't extend complex selector >.",
        ),
    ] {
        let error = sheets.compile(DartSassVersion::V1_108_2).unwrap_err();
        assert!(error.contains(message), "{sheets:?}: {error}");
    }
}

#[test]
fn the_url_function_of_an_import_may_have_escapes() {
    let sheets = Sheets(&[
        ("main.scss", "@use 'plain';"),
        ("plain.css", "@import \\75 rl(http://example.org);"),
    ]);
    assert_eq!(
        sheets.compile(DartSassVersion::V1_108_2).as_deref(),
        Ok("@import url(http://example.org);\n")
    );
}

#[test]
fn members_and_keywords_keep_their_order() {
    // The names have another order in the first sheet than in the second one.
    let first = "@function f($a...) { @return meta.keywords($a); }\n";
    compile("a { $z: 1; $y: 2; $x: 3; }", DartSassVersion::V1_108_2).unwrap();
    for version in MODERN {
        let source =
            format!("@use 'sass:meta';\n{first}a {{ b: meta.inspect(f($x: 1, $z: 2, $y: 3)); }}");
        assert_eq!(
            compile(&source, version).as_deref(),
            Ok("a {\n  b: (x: 1, z: 2, y: 3);\n}\n")
        );
        let sheets = Sheets(&[
            (
                "main.scss",
                "@use 'sass:meta';\n@use 'both';\n\
                 a { b: meta.inspect(meta.module-variables('both')); }",
            ),
            ("_both.scss", "@forward 'one' as p-*;\n$y: 1;\n$x: 2;"),
            ("_one.scss", "$z: 3;\n$a: 4;"),
        ]);
        assert_eq!(
            sheets.compile(version).as_deref(),
            Ok("a {\n  b: (\"p-z\": 3, \"p-a\": 4, \"y\": 1, \"x\": 2);\n}\n")
        );
    }
}

#[test]
fn a_member_that_a_forward_hides_cannot_be_used() {
    for (entry, forward, message) in [
        (
            "a { b: m.$x; }",
            "@forward 'one' hide $x;",
            "Undefined variable.",
        ),
        (
            "a { b: m.$x; }",
            "@forward 'one' show $y;",
            "Undefined variable.",
        ),
        ("a { @include m.f; }", "@forward 'one' show f;", ""),
        (
            "a { @include m.f; }",
            "@forward 'one' hide f;",
            "Undefined mixin.",
        ),
    ] {
        let source = format!("@use 'm';\n{entry}");
        let files: Vec<(&'static str, &'static str)> = vec![
            ("main.scss", Box::leak(source.into_boxed_str())),
            ("_m.scss", forward),
            ("_one.scss", "$x: 1;\n$y: 2;\n@mixin f { c: d; }"),
        ];
        let result = Sheets(Box::leak(files.into_boxed_slice())).compile(DartSassVersion::V1_108_2);
        match result {
            Ok(css) => assert_eq!((css.as_str(), message), ("a {\n  c: d;\n}\n", "")),
            Err(e) => assert!(!message.is_empty() && e.contains(message), "{forward}: {e}"),
        }
    }
}

#[test]
fn split_gives_the_characters_and_keeps_the_quotes() {
    for (arguments, expected) in [
        ("'ab', ''", r#"["a", "b"]"#),
        ("'', ','", "[]"),
        ("a-b-c, '-'", "[a, b, c]"),
        ("'a-b-c', '-', 1", r#"["a", "b-c"]"#),
    ] {
        let source =
            format!("@use 'sass:string';\na {{ b: meta.inspect(string.split({arguments})); }}");
        let source = format!("@use 'sass:meta';\n{source}");
        assert_eq!(
            compile(&source, DartSassVersion::V1_108_2),
            Ok(format!("a {{\n  b: {expected};\n}}\n"))
        );
    }
}

#[test]
fn a_comment_may_follow_a_configuration() {
    let sheets = Sheets(&[
        ("main.scss", "@use 'one' with ($x: 2) /* a */ ; // b\n"),
        ("_one.scss", "$x: 1 !default;\na { b: $x; }"),
    ]);
    for version in MODERN {
        assert_eq!(sheets.compile(version).as_deref(), Ok("a {\n  b: 2;\n}\n"));
    }
}
