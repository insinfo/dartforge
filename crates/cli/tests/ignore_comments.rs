//! The `ignore` comments of a program as the analyzer of each SDK reads and checks
//! them (`IgnoreValidator`): what silences a diagnostic, the repeated names, and
//! those that `cannot-ignore` lists (FE150). Each program has what `dart analyze`
//! 3.6.2 and 3.14.5 said of it.
use std::process::Command;

struct Case {
    name: &'static str,
    options: &'static str,
    /// `base.yaml`, for the options that include it.
    included: &'static str,
    file: &'static str,
    program: &'static str,
    /// The code, severity, line, column and length of each report, with 3.6.2 and
    /// with 3.14.5.
    expected: [&'static [&'static str]; 2],
}

const CASES: &[Case] = &[
    Case {
        name: "lint_line",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_print\n  1;\n}\n",
        expected: [&[], &["unignorable_ignore WARNING 2:14:11"]],
    },
    Case {
        name: "lint_file",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "// ignore_for_file: avoid_print\nvoid main() {\n  1;\n}\n",
        expected: [&[], &["unignorable_ignore WARNING 1:21:11"]],
    },
    Case {
        name: "nothing_there",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_print\n  var x = 1;\n  x++;\n}\n",
        expected: [
            &["unused_local_variable WARNING 3:7:1"],
            &[
                "unignorable_ignore WARNING 2:14:11",
                "unused_local_variable WARNING 3:7:1",
            ],
        ],
    },
    Case {
        name: "rule_off",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_print\n  1;\n}\n",
        expected: [&[], &["unignorable_ignore WARNING 2:14:11"]],
    },
    Case {
        name: "unknown_name",
        options: "analyzer:\n  cannot-ignore:\n    - not_a_code\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: not_a_code\n  1;\n}\n",
        expected: [&[], &["unignorable_ignore WARNING 2:14:10"]],
    },
    Case {
        name: "upper_option",
        options: "analyzer:\n  cannot-ignore:\n    - Avoid_Print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_PRINT\n  1;\n}\n",
        expected: [&[], &["unignorable_ignore WARNING 2:14:11"]],
    },
    Case {
        name: "twice",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_print, avoid_print\n  1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 2:27:11"],
            &[
                "unignorable_ignore WARNING 2:14:11",
                "unignorable_ignore WARNING 2:27:11",
            ],
        ],
    },
    Case {
        name: "file_and_line",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "// ignore_for_file: avoid_print, avoid_print\nvoid main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &[
                "duplicate_ignore WARNING 1:34:11",
                "duplicate_ignore WARNING 3:14:11",
                "duplicate_ignore WARNING 3:50:21",
            ],
            &[
                "unignorable_ignore WARNING 1:21:11",
                "unignorable_ignore WARNING 1:34:11",
                "unignorable_ignore WARNING 3:14:11",
                "duplicate_ignore WARNING 3:50:21",
            ],
        ],
    },
    Case {
        name: "dup_line",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 2:37:21"],
            &["duplicate_ignore WARNING 2:37:21"],
        ],
    },
    Case {
        name: "dup_two_comments",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1; // ignore: unused_local_variable\n}\n",
        expected: [
            &["duplicate_ignore WARNING 3:25:21"],
            &["duplicate_ignore WARNING 3:25:21"],
        ],
    },
    Case {
        name: "dup_types",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: type=warning, type=warning\n  var x = 1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 2:28:12"],
            &["duplicate_ignore WARNING 2:28:12"],
        ],
    },
    Case {
        name: "dup_types_file",
        options: "",
        included: "",
        file: "a.dart",
        program: "// ignore_for_file: type=lint\nvoid main() {\n  // ignore: type=lint\n  1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 3:14:9"],
            &["duplicate_ignore WARNING 3:14:9"],
        ],
    },
    Case {
        name: "dup_ignored_file",
        options: "",
        included: "",
        file: "a.dart",
        program: "// ignore_for_file: duplicate_ignore\nvoid main() {\n  // ignore: unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "dup_ignored_line",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: duplicate_ignore\n  // ignore: unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "unig_ignored_file",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "// ignore_for_file: unignorable_ignore\nvoid main() {\n  // ignore: avoid_print\n  1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "unig_errors_ignore",
        options: "analyzer:\n  errors:\n    unignorable_ignore: ignore\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_print\n  1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "unig_errors_error",
        options: "analyzer:\n  errors:\n    unignorable_ignore: error\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_print\n  1;\n}\n",
        expected: [&[], &["unignorable_ignore ERROR 2:14:11"]],
    },
    Case {
        name: "severity_warning",
        options: "analyzer:\n  cannot-ignore:\n    - warning\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable WARNING 3:7:1"],
            &[
                "unignorable_ignore WARNING 2:14:21",
                "unused_local_variable WARNING 3:7:1",
            ],
        ],
    },
    Case {
        name: "severity_error",
        options: "analyzer:\n  cannot-ignore:\n    - error\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: undefined_identifier, invalid_assignment\n  int y = x;\n  y;\n}\n",
        expected: [
            &["undefined_identifier ERROR 3:11:1"],
            &[
                "unignorable_ignore WARNING 2:14:20",
                "unignorable_ignore WARNING 2:36:18",
                "undefined_identifier ERROR 3:11:1",
            ],
        ],
    },
    Case {
        name: "severity_upper",
        options: "analyzer:\n  cannot-ignore:\n    - WARNING\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "lowered",
        options: "analyzer:\n  errors:\n    undefined_identifier: warning\n  cannot-ignore:\n    - error\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: undefined_identifier\n  x;\n}\n",
        expected: [&["undefined_identifier WARNING 3:3:1"], &[]],
    },
    Case {
        name: "lowered_warning",
        options: "analyzer:\n  errors:\n    undefined_identifier: warning\n  cannot-ignore:\n    - warning\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: undefined_identifier\n  x;\n}\n",
        expected: [
            &["undefined_identifier WARNING 3:3:1"],
            &[
                "unignorable_ignore WARNING 2:14:20",
                "undefined_identifier WARNING 3:3:1",
            ],
        ],
    },
    Case {
        name: "raised",
        options: "analyzer:\n  errors:\n    unused_local_variable: error\n  cannot-ignore:\n    - error\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable ERROR 3:7:1"],
            &[
                "unignorable_ignore WARNING 2:14:21",
                "unused_local_variable ERROR 3:7:1",
            ],
        ],
    },
    Case {
        name: "raised_was_warning",
        options: "analyzer:\n  errors:\n    unused_local_variable: error\n  cannot-ignore:\n    - warning\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [&["unused_local_variable ERROR 3:7:1"], &[]],
    },
    Case {
        name: "errors_ignore",
        options: "analyzer:\n  errors:\n    unused_local_variable: ignore\n  cannot-ignore:\n    - warning\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "unique_name",
        options: "analyzer:\n  cannot-ignore:\n    - unused_local_variable\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: body_might_complete_normally_nullable\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable WARNING 4:7:1"],
            &[
                "unignorable_ignore WARNING 3:14:21",
                "unused_local_variable WARNING 4:7:1",
            ],
        ],
    },
    Case {
        name: "included",
        options: "include: base.yaml\nanalyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "analyzer:\n  cannot-ignore:\n    - unused_local_variable\n",
        file: "a.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable WARNING 3:7:1"],
            &[
                "unignorable_ignore WARNING 2:14:11",
                "unignorable_ignore WARNING 2:27:21",
                "unused_local_variable WARNING 3:7:1",
            ],
        ],
    },
    Case {
        name: "included_error",
        options: "include: base.yaml\nanalyzer:\n  errors:\n    unused_local_variable: error\n",
        included: "analyzer:\n  cannot-ignore:\n    - error\n",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [&["unused_local_variable ERROR 3:7:1"], &[]],
    },
    Case {
        name: "included_error2",
        options: "include: base.yaml\nanalyzer:\n  cannot-ignore:\n    - error\n",
        included: "analyzer:\n  errors:\n    unused_local_variable: error\n",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable ERROR 3:7:1"],
            &[
                "unignorable_ignore WARNING 2:14:21",
                "unused_local_variable ERROR 3:7:1",
            ],
        ],
    },
    Case {
        name: "by_type",
        options: "analyzer:\n  cannot-ignore:\n    - unused_local_variable\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: type=warning\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable WARNING 3:7:1"],
            &["unused_local_variable WARNING 3:7:1"],
        ],
    },
    Case {
        name: "underscore",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: _x, unused_local_variable, _x\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable WARNING 3:7:1"],
            &["duplicate_ignore WARNING 2:41:2"],
        ],
    },
    Case {
        name: "plugin_then",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: some/other, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&["unused_local_variable WARNING 3:7:1"], &[]],
    },
    Case {
        name: "plugin_after",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable, some/unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &["duplicate_ignore WARNING 2:37:21"]],
    },
    Case {
        name: "plugin_only",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: some/unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["unused_local_variable WARNING 3:7:1"],
            &["unused_local_variable WARNING 3:7:1"],
        ],
    },
    Case {
        name: "plugin_bad",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable, some/, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "type_span",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: type = lint, type  =  lint\n  1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 2:27:13"],
            &["duplicate_ignore WARNING 2:27:13"],
        ],
    },
    Case {
        name: "type_and_name",
        options: "",
        included: "",
        file: "a.dart",
        program: "// ignore_for_file: type=warning\nvoid main() {\n  // ignore: unused_local_variable, type=warning text\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "dup_own_line",
        options: "",
        included: "",
        file: "a.dart",
        program: "// ignore_for_file: duplicate_ignore, duplicate_ignore\nvoid main() {}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "dup_cannot",
        options: "analyzer:\n  cannot-ignore:\n    - duplicate_ignore\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: duplicate_ignore\n  // ignore: unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 3:37:21"],
            &[
                "unignorable_ignore WARNING 2:14:16",
                "duplicate_ignore WARNING 3:37:21",
            ],
        ],
    },
    Case {
        name: "dup_errors_ignore",
        options: "analyzer:\n  errors:\n    duplicate_ignore: ignore\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "dup_syntax",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: unused_local_variable, unused_local_variable\n  var x = 1\n}\n",
        expected: [
            &[
                "duplicate_ignore WARNING 2:37:21",
                "expected_token ERROR 3:11:1",
            ],
            &[
                "duplicate_ignore WARNING 2:37:21",
                "expected_token ERROR 3:11:1",
            ],
        ],
    },
    Case {
        name: "dup_type_warning",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: type=warning\n  // ignore: unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "dup_upper",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: Unused_Local_Variable, unused_local_variable, TYPE=Lint, type=lint\n  var x = 1;\n}\n",
        expected: [
            &[
                "duplicate_ignore WARNING 2:37:21",
                "duplicate_ignore WARNING 2:71:9",
            ],
            &[
                "duplicate_ignore WARNING 2:37:21",
                "duplicate_ignore WARNING 2:71:9",
            ],
        ],
    },
    Case {
        name: "cr",
        options: "",
        included: "",
        file: "a.dart",
        program: "void main() {\r\n  // ignore: unused_local_variable, unused_local_variable\r\n  var x = 1;\r\n}\r\n",
        expected: [
            &["duplicate_ignore WARNING 2:37:21"],
            &["duplicate_ignore WARNING 2:37:21"],
        ],
    },
    Case {
        name: "lowered_include",
        options: "include: base.yaml\nanalyzer:\n  errors:\n    undefined_identifier: warning\n",
        included: "analyzer:\n  cannot-ignore:\n    - error\n",
        file: "a.dart",
        program: "void main() {\n  // ignore: undefined_identifier\n  x;\n}\n",
        expected: [
            &["undefined_identifier WARNING 3:3:1"],
            &[
                "unignorable_ignore WARNING 2:14:20",
                "undefined_identifier WARNING 3:3:1",
            ],
        ],
    },
    Case {
        name: "new_code",
        options: "analyzer:\n  cannot-ignore:\n    - warning\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: deprecated_extend, experimental_member_use, unused_element\n  1;\n}\n",
        expected: [
            &[],
            &[
                "unignorable_ignore WARNING 2:14:17",
                "unignorable_ignore WARNING 2:33:23",
                "unignorable_ignore WARNING 2:58:14",
            ],
        ],
    },
    Case {
        name: "error_upper_code",
        options: "analyzer:\n  cannot-ignore:\n    - Error\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: undefined_identifier, error\n  x;\n}\n",
        expected: [&[], &["unignorable_ignore WARNING 2:36:5"]],
    },
    Case {
        name: "plugin",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.dart",
        program: "void main() {\n  // ignore: some/avoid_print\n  1;\n}\n",
        expected: [&[], &["unignorable_ignore WARNING 2:14:11"]],
    },
    Case {
        name: "generated_freezed",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.freezed.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 2:50:21"],
            &[
                "unignorable_ignore WARNING 2:14:11",
                "duplicate_ignore WARNING 2:50:21",
            ],
        ],
    },
    Case {
        name: "generated_g",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.g.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&["duplicate_ignore WARNING 2:50:21"], &[]],
    },
    Case {
        name: "generated_g_part",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.g.part.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 2:50:21"],
            &[
                "unignorable_ignore WARNING 2:14:11",
                "duplicate_ignore WARNING 2:50:21",
            ],
        ],
    },
    Case {
        name: "generated_mocks",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.mocks.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [
            &["duplicate_ignore WARNING 2:50:21"],
            &[
                "unignorable_ignore WARNING 2:14:11",
                "duplicate_ignore WARNING 2:50:21",
            ],
        ],
    },
    Case {
        name: "generated_pb",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.pb.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&["duplicate_ignore WARNING 2:50:21"], &[]],
    },
    Case {
        name: "generated_pbjson",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.pbjson.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&["duplicate_ignore WARNING 2:50:21"], &[]],
    },
    Case {
        name: "generated_template",
        options: "analyzer:\n  cannot-ignore:\n    - avoid_print\n",
        included: "",
        file: "a.template.dart",
        program: "void main() {\n  // ignore: avoid_print, unused_local_variable, unused_local_variable\n  var x = 1;\n}\n",
        expected: [&["duplicate_ignore WARNING 2:50:21"], &[]],
    },
    Case {
        name: "rule_with_the_name_of_a_code",
        options: "analyzer:\n  cannot-ignore:\n    - warning\nlinter:\n  rules:\n    - unnecessary_final\n",
        included: "",
        file: "a.dart",
        program: "void f(int a) {}\nvoid main() {\n  // ignore: unnecessary_final\n  final x = 1;\n  f(x);\n}\n",
        expected: [
            &["unnecessary_final INFO 4:3:5"],
            &[
                "unnecessary_final INFO 4:3:5",
                "unignorable_ignore WARNING 3:14:17",
            ],
        ],
    },
    Case {
        name: "rule_with_the_name_of_a_code_info",
        options: "analyzer:\n  cannot-ignore:\n    - info\nlinter:\n  rules:\n    - unnecessary_final\n",
        included: "",
        file: "a.dart",
        program: "void f(int a) {}\nvoid main() {\n  // ignore: unnecessary_final\n  final x = 1;\n  f(x);\n}\n",
        expected: [&[], &[]],
    },
    Case {
        name: "rule_with_the_name_of_a_code_raised",
        options: "analyzer:\n  errors:\n    unnecessary_final: error\n  cannot-ignore:\n    - error\nlinter:\n  rules:\n    - unnecessary_final\n",
        included: "",
        file: "a.dart",
        program: "void f(int a) {}\nvoid main() {\n  // ignore: unnecessary_final\n  final x = 1;\n  f(x);\n}\n",
        expected: [
            &["unnecessary_final ERROR 4:3:5"],
            &[
                "unnecessary_final ERROR 4:3:5",
                "unignorable_ignore WARNING 3:14:17",
            ],
        ],
    },
    Case {
        name: "rule_with_the_name_of_a_code_was",
        options: "analyzer:\n  errors:\n    unnecessary_final: error\n  cannot-ignore:\n    - warning\nlinter:\n  rules:\n    - unnecessary_final\n",
        included: "",
        file: "a.dart",
        program: "void f(int a) {}\nvoid main() {\n  // ignore: unnecessary_final\n  final x = 1;\n  f(x);\n}\n",
        expected: [&["unnecessary_final ERROR 4:3:5"], &[]],
    },
];

#[test]
fn the_ignore_comments_are_those_of_each_analyzer() {
    let mut wrong = Vec::new();
    for (sdk, version) in ["3.6.2", "3.14.5"].into_iter().enumerate() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write("version", version);
        write(
            "sdk/libraries.json",
            r#"{"dartdevc":{"libraries":{"core":{"uri":"core/core.dart","patches":[]}}}}"#,
        );
        write(
            "sdk/core/core.dart",
            "class Object {} class bool {} class num {} class int extends num {} class double extends num {} class Null {} class String {}\n",
        );
        for case in CASES {
            let at = |file: &str| format!("{}/{file}", case.name);
            write(
                &at("pubspec.yaml"),
                "name: p\nenvironment:\n  sdk: ^3.6.0\n",
            );
            write(&at("analysis_options.yaml"), case.options);
            write(&at("base.yaml"), case.included);
            write(&at(case.file), case.program);
            let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
                .args(["analyze", "--format=json", "--sdk-path"])
                .arg(root.join("sdk"))
                .arg(root.join(case.name).join(case.file))
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.is_empty(), "{} with {version}: {stderr}", case.name);
            let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
            let found: Vec<String> = (report["diagnostics"].as_array().unwrap().iter())
                .map(|d| {
                    let [start, end] = ["start", "end"].map(|at| &d["location"]["range"][at]);
                    let number = |v: &serde_json::Value| v.as_u64().unwrap();
                    format!(
                        "{} {} {}:{}:{}",
                        d["code"].as_str().unwrap(),
                        d["severity"].as_str().unwrap(),
                        number(&start["line"]),
                        number(&start["column"]),
                        number(&end["offset"]) - number(&start["offset"]),
                    )
                })
                .collect();
            let mut found = found;
            found.sort();
            let mut expected = case.expected[sdk].to_vec();
            expected.sort();
            if found != expected {
                wrong.push(format!(
                    "{} with {version}: {found:?}, not {expected:?}",
                    case.name
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
