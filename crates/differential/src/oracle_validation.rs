//! Validate corpus oracles without mistaking web-only VM rejection for a result.

use crate::{Output, ProgramResult};

impl ProgramResult {
    /// Reports an invalid corpus oracle, preserving declared web-only divergence.
    ///
    /// JS corpus validation requires DDC to complete normally. The VM must also
    /// complete normally, except for an explicitly declared divergence with a
    /// CFE platform-library rejection. Native validation always requires the VM.
    /// Negative compilation cases have already been normalized by the runners.
    /// This does not replace the separate check that declared divergences occur.
    ///
    /// # Errors
    /// Returns the executor, exit code and diagnostic when an oracle failed.
    ///
    /// ```
    /// use dartforge_differential::{Output, Program, ProgramResult};
    /// let output = Output { stdout: "ok\n".into(), stderr: String::new(), code: 0 };
    /// let result = ProgramResult { program: Program::test("example"),
    ///     dart: output.clone(), ddc: output, forge: None, native: false,
    ///     production: None, production_oracle: None, jit: None, alternative: None };
    /// assert!(result.oracle_failure().is_none());
    /// ```
    ///
    /// On a `// sdk-wrong:` program the three tools are wrong, and one may refuse
    /// or stop a valid program: only a tool that did not run invalidates it.
    pub fn oracle_failure(&self) -> Option<String> {
        if self.program.sdk_wrong.is_some() {
            return [("Dart VM", &self.dart), ("DDC", &self.ddc)]
                .into_iter()
                .take(if self.native { 1 } else { 2 })
                .find(|(_, output)| did_not_run(output))
                .map(|(executor, output)| failure(executor, output));
        }
        if !self.native && self.ddc.code != 0 && self.program.ddc_wrong.is_none() {
            return Some(failure("DDC", &self.ddc));
        }
        let declared_web_rejection = !self.native
            && !self.program.compile_error
            && self.program.reference_is_ddc()
            && vm_platform_rejection(&self.dart);
        if self.dart.code != 0 && !declared_web_rejection {
            return Some(failure("Dart VM", &self.dart));
        }
        None
    }
}

impl ProgramResult {
    /// Whether DDC and the VM relate as the header declares: they differ on a
    /// declared web divergence or DDC defect, match on every other program,
    /// and are not compared on a `// sdk-wrong:` one, where both are wrong.
    pub fn ddc_as_declared(&self) -> bool {
        self.program.sdk_wrong.is_some()
            || self.ddc_vs_dart().is_none() != self.program.expects_ddc_difference()
    }

    /// The checks of the `// vm-wrong:` and `// sdk-wrong:` markers that need
    /// no other executor than those the mode runs (the report applies them
    /// too): an expected output file without the marker, a missing or empty
    /// expected output, or a VM that prints it (the marker is obsolete). For
    /// `sdk-wrong`, also a header that excludes it, an incomplete text, and,
    /// outside the native mode, a DDC that prints the expected output. `None`
    /// when none fails, and for a program with neither marker nor file.
    pub fn marker_failure(&self) -> Option<String> {
        let path = || crate::corpus::expected_path(&self.program.entry);
        if let Some(orphan) = &self.program.expected_orphan {
            return Some(if self.program.expected_marker().is_none() {
                format!(
                    "{} exists but the header has no vm-wrong or sdk-wrong marker",
                    orphan.display()
                )
            } else {
                format!(
                    "{} is not read: the expected output is {}",
                    orphan.display(),
                    path().display()
                )
            });
        }
        let marker = self.program.expected_marker()?;
        if let Some(text) = &self.program.sdk_wrong {
            for (other, declared) in [
                ("vm-wrong", &self.program.vm_wrong),
                ("ddc-wrong", &self.program.ddc_wrong),
                ("diverge-ddc", &self.program.diverge_ddc),
            ] {
                if declared.is_some() {
                    return Some(format!("declares sdk-wrong and {other}: only one applies"));
                }
            }
            if let Some(failure) = crate::corpus::sdk_wrong_text_failure(text) {
                return Some(format!("declares sdk-wrong but {failure}"));
            }
        }
        let expected = match self.expected() {
            Some(e) if !e.stdout.is_empty() => e,
            _ => {
                return Some(format!(
                    "declares {marker} but {} is missing or empty",
                    path().display()
                ));
            }
        };
        let prints = |output: &Output| crate::report::compare(&expected, output).is_none();
        if self.program.sdk_wrong.is_some() {
            return if prints(&self.dart) {
                Some(obsolete_sdk_wrong("the VM"))
            } else if !self.native && prints(&self.ddc) {
                Some(obsolete_sdk_wrong("dartdevc"))
            } else {
                None
            };
        }
        if prints(&self.dart) {
            return Some(
                "declares vm-wrong but the VM prints the expected output (obsolete marker)"
                    .to_string(),
            );
        }
        None
    }

    /// Why the `// sdk-wrong:` marker of the program does not hold, if it does
    /// not: one of [`ProgramResult::marker_failure`], a tool that did not run,
    /// or `dart2js -O2` (`dart2js`) printing the expected output; `registered`
    /// says whether a defect (`UP30`) is in `docs/BUGS-DART-UPSTREAM.md`.
    /// `None` for a program without the marker.
    ///
    /// ```
    /// use dartforge_differential::{Output, Program, ProgramResult};
    /// let out = |s: &str| Output { stdout: s.into(), stderr: String::new(), code: 0 };
    /// let mut program = Program::test("example");
    /// program.sdk_wrong = Some("UP30, language specification, \"Types\": reason".into());
    /// program.expected = Some(out("right\n"));
    /// let result = ProgramResult { program, dart: out("wrong\n"), ddc: out("wrong\n"),
    ///     forge: None, native: false, production: None, production_oracle: None,
    ///     jit: None, alternative: None };
    /// let known = |number: &str| number == "UP30";
    /// assert!(result.sdk_wrong_failure(Some(&out("wrong\n")), known).is_none());
    /// assert!(result.sdk_wrong_failure(Some(&out("right\n")), known).is_some());
    /// ```
    pub fn sdk_wrong_failure(
        &self,
        dart2js: Option<&Output>,
        registered: impl Fn(&str) -> bool,
    ) -> Option<String> {
        if let Some(failure) = self.marker_failure() {
            return Some(failure);
        }
        let number = crate::corpus::upstream_number(self.program.sdk_wrong.as_ref()?)?;
        if !registered(number) {
            return Some(format!(
                "declares sdk-wrong but {number} is not in {UPSTREAM_DEFECTS}"
            ));
        }
        let expected = self.program.expected.as_ref()?;
        let Some(dart2js) = dart2js else {
            return Some("declares sdk-wrong but dart2js -O2 was not run".to_string());
        };
        let mut tools = vec![("the VM", &self.dart), ("dart2js -O2", dart2js)];
        if !self.native {
            tools.push(("dartdevc", &self.ddc));
        }
        if let Some((tool, output)) = tools.into_iter().find(|(_, output)| did_not_run(output)) {
            return Some(format!(
                "declares sdk-wrong but {tool} did not run ({})",
                output.first_stderr_line()
            ));
        }
        crate::report::compare(expected, dart2js)
            .is_none()
            .then(|| obsolete_sdk_wrong("dart2js -O2"))
    }

    /// Why the `// vm-wrong:` marker of the program does not hold, if it
    /// does not: one of [`ProgramResult::marker_failure`], or
    /// `dart2js -O2` (`dart2js`, which supports it) does not print exactly
    /// the expected output. `None` for a program without the marker.
    ///
    /// ```
    /// use dartforge_differential::{Output, Program, ProgramResult};
    /// let out = |s: &str| Output { stdout: s.into(), stderr: String::new(), code: 0 };
    /// let mut program = Program::test("example");
    /// program.vm_wrong = Some("unchecked covariant write".into());
    /// program.expected = Some(out("TypeError\n"));
    /// let result = ProgramResult { program, dart: out("ok\n"), ddc: out("ok\n"),
    ///     forge: None, native: false, production: None, production_oracle: None,
    ///     jit: None, alternative: None };
    /// assert!(result.vm_wrong_failure(Some(&out("TypeError\n"))).is_none());
    /// ```
    pub fn vm_wrong_failure(&self, dart2js: Option<&Output>) -> Option<String> {
        if let Some(failure) = self.marker_failure() {
            return Some(failure);
        }
        self.program.vm_wrong.as_ref()?;
        let expected = self.program.expected.as_ref()?;
        match dart2js {
            None => Some("declares vm-wrong but dart2js -O2 was not run".to_string()),
            Some(d) => crate::report::compare(expected, d).map(|div| {
                format!(
                    "declares vm-wrong but dart2js -O2 does not print the expected output ({div:?}; stderr: {})",
                    d.first_stderr_line()
                )
            }),
        }
    }
}

impl ProgramResult {
    /// Why the `// prod-follows-dart2js:` marker of the program does not hold,
    /// if it does not: another marker that excludes it, a `dart2js -O1` (`dart2js`)
    /// that failed, or one that prints what DDC or the VM prints. `None` for a
    /// program without the marker.
    pub fn prod_follows_dart2js_failure(&self, dart2js: &Output) -> Option<String> {
        self.program.prod_follows_dart2js.as_ref()?;
        let why =
            if self.program.prod_follows_vm.is_some() || self.program.expected_marker().is_some() {
                "another marker gives the reference of the production profile".to_string()
            } else if dart2js.code != 0 {
                failure("dart2js -O1", dart2js)
            } else if crate::report::compare(&self.ddc, dart2js).is_none() {
                "dart2js -O1 prints what DDC prints: remove the marker".to_string()
            } else if crate::report::compare(&self.dart, dart2js).is_none() {
                "dart2js -O1 prints what the VM prints: remove it, or prod-follows-vm".to_string()
            } else {
                return None;
            };
        Some(format!("declares prod-follows-dart2js but {why}"))
    }
}

/// Runs dart2js on a `// vm-wrong:`, `// sdk-wrong:` or
/// `// prod-follows-dart2js:` program and returns why its marker does not hold
/// ([`ProgramResult::vm_wrong_failure`], [`ProgramResult::sdk_wrong_failure`],
/// [`ProgramResult::prod_follows_dart2js_failure`]); `None` without a marker.
pub fn check_marker(env: &crate::Environment, r: &ProgramResult) -> Option<String> {
    if let Some(failure) = r.marker_failure() {
        return Some(failure);
    }
    if r.program.prod_follows_dart2js.is_some() {
        let dir = env.output_dir("dart2js-names", &r.program);
        let d = crate::oracles::dart2js_names_oracle(env, &r.program, &dir);
        if let Some(failure) = r.prod_follows_dart2js_failure(&d) {
            return Some(failure);
        }
    }
    r.program.expected_marker()?;
    let d = crate::oracles::dart2js_oracle(env, &r.program, &env.output_dir("dart2js", &r.program));
    if r.program.sdk_wrong.is_none() {
        return r.vm_wrong_failure(Some(&d));
    }
    let defects = std::fs::read_to_string(env.root.join(UPSTREAM_DEFECTS)).unwrap_or_default();
    r.sdk_wrong_failure(Some(&d), |number| is_registered(&defects, number))
}

/// The register of the defects of the official Dart tools.
const UPSTREAM_DEFECTS: &str = "docs/BUGS-DART-UPSTREAM.md";

/// Whether the register `defects` has the entry of `number` (`### UP30`).
pub fn is_registered(defects: &str, number: &str) -> bool {
    defects.lines().any(|line| {
        line.strip_prefix("### ")
            .is_some_and(|title| title.split_whitespace().next() == Some(number))
    })
}

/// What a tool that now prints the expected output of a `// sdk-wrong:`
/// program asks for.
fn obsolete_sdk_wrong(tool: &str) -> String {
    format!(
        "declares sdk-wrong but {tool} prints the expected output: change the marker to vm-wrong, or remove it"
    )
}

/// The harness could not run the tool, or stopped it at the time limit.
fn did_not_run(output: &Output) -> bool {
    output.code < 0
}

fn failure(executor: &str, output: &Output) -> String {
    format!(
        "{executor} exited with {}: {}",
        output.code,
        output.first_stderr_line()
    )
}

fn vm_platform_rejection(output: &Output) -> bool {
    output.code == 254
        && output.stderr.lines().any(|line| {
            let Some((location, message)) = line.split_once(": Error: Dart library '") else {
                return false;
            };
            let Some((_, position)) = location.rsplit_once(".dart:") else {
                return false;
            };
            let Some((line, column)) = position.split_once(':') else {
                return false;
            };
            let valid_position = [line, column]
                .iter()
                .all(|n| n.parse::<usize>().is_ok_and(|n| n > 0));
            valid_position
                && message
                    .strip_suffix("' is not available on this platform.")
                    .is_some_and(|uri| {
                        uri.starts_with("dart:") && uri.len() > "dart:".len() && !uri.contains('\'')
                    })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Program, process::TIMEOUT_CODE};

    fn output(code: i32, stderr: &str) -> Output {
        Output {
            stdout: String::new(),
            stderr: stderr.into(),
            code,
        }
    }

    fn result(dart: Output, ddc: Output, declared: bool, native: bool) -> ProgramResult {
        let mut program = Program::test("oracle-validation");
        program.diverge_ddc = declared.then(|| "web behavior".into());
        ProgramResult {
            program,
            dart,
            ddc,
            forge: None,
            native,
            production: None,
            production_oracle: None,
            jit: None,
            alternative: None,
        }
    }

    fn out(stdout: &str) -> Output {
        Output {
            stdout: stdout.into(),
            stderr: String::new(),
            code: 0,
        }
    }

    fn vm_wrong(dart: &str, expected: Option<&str>) -> ProgramResult {
        let mut r = result(out(dart), out(dart), false, false);
        r.program.vm_wrong = Some("the VM skips a covariant check".into());
        r.program.expected = Some(out(expected.unwrap_or("")));
        r
    }

    #[test]
    fn prod_follows_dart2js_holds_when_the_three_tools_differ() {
        let out = |text: &str| Output {
            stdout: text.into(),
            ..output(0, "")
        };
        let mut r = result(out("vm\n"), out("ddc\n"), true, false);
        assert_eq!(r.prod_follows_dart2js_failure(&out("ddc\n")), None);
        r.program.prod_follows_dart2js = Some("the names of the classes".into());
        assert_eq!(r.prod_follows_dart2js_failure(&out("dart2js\n")), None);
        for (dart2js, reason) in [
            (out("ddc\n"), "what DDC prints"),
            (out("vm\n"), "what the VM prints"),
            (output(1, "crash"), "exited with 1"),
        ] {
            let failure = r.prod_follows_dart2js_failure(&dart2js).unwrap();
            assert!(failure.contains(reason), "{failure}");
        }
        // The production profile answers to it, and the development one to DDC.
        r.production_oracle = Some(out("dart2js\n"));
        r.production = Some(out("dart2js\n"));
        r.forge = Some(out("ddc\n"));
        assert!(r.ok());
        // The VM and DDC may agree: the development profile answers to both.
        r.program.diverge_ddc = None;
        r.ddc = out("vm\n");
        assert_eq!(r.prod_follows_dart2js_failure(&out("dart2js\n")), None);
        assert!(!r.ok());
        r.forge = Some(out("vm\n"));
        assert!(r.ok());
        r.program.prod_follows_vm = Some("the VM".into());
        assert!(r.prod_follows_dart2js_failure(&out("dart2js\n")).is_some());
    }

    #[test]
    fn prod_list_class_changes_only_the_declared_lines() {
        let text = "List<int>\nof 'JSArray<int>': 'List<int>' is not 'List<num>'\nList<int>\n";
        let mut r = result(out(text), out(text), false, false);
        r.forge = Some(out(text));
        r.program.prod_list_class = vec![1, 2];
        for (production, equal) in [
            (text, false),
            (
                "JSArray<int>\nof 'JSArray<int>': 'JSArray<int>' is not 'List<num>'\nList<int>\n",
                true,
            ),
            (
                "JSArray<int>\nof 'JSArray<int>': 'JSArray<int>' is not 'List<num>'\nJSArray<int>\n",
                false,
            ),
        ] {
            r.production = Some(out(production));
            assert_eq!(r.ok(), equal, "{production}");
        }
    }

    #[test]
    fn vm_wrong_holds_when_dart2js_prints_the_expected_output_and_the_vm_does_not() {
        let r = vm_wrong("ok\n", Some("TypeError\n"));
        assert_eq!(r.vm_wrong_failure(Some(&out("TypeError\n"))), None);
        assert_eq!(*r.reference(), out("TypeError\n"));
        assert_eq!(r.production_reference().as_ref(), &out("TypeError\n"));
    }

    #[test]
    fn vm_wrong_fails_when_the_vm_prints_the_expected_output() {
        let r = vm_wrong("TypeError\n", Some("TypeError\n"));
        let failure = r.vm_wrong_failure(Some(&out("TypeError\n"))).unwrap();
        assert!(failure.contains("obsolete"), "{failure}");
    }

    #[test]
    fn vm_wrong_fails_when_dart2js_does_not_print_the_expected_output() {
        let r = vm_wrong("ok\n", Some("TypeError\n"));
        let failure = r.vm_wrong_failure(Some(&out("ok\n"))).unwrap();
        assert!(failure.contains("dart2js -O2"), "{failure}");
        assert!(r.vm_wrong_failure(None).is_some());
    }

    #[test]
    fn vm_wrong_fails_without_the_expected_output() {
        let r = vm_wrong("ok\n", None);
        let failure = r.vm_wrong_failure(Some(&out("TypeError\n"))).unwrap();
        assert!(failure.contains("missing"), "{failure}");
    }

    #[test]
    fn programs_without_the_marker_have_no_vm_wrong_failure() {
        let r = result(out("ok\n"), out("ok\n"), false, false);
        assert_eq!(r.vm_wrong_failure(None), None);
        assert_eq!(r.marker_failure(), None);
    }

    #[test]
    fn an_expected_output_without_the_marker_fails() {
        let mut r = result(out("ok\n"), out("ok\n"), false, false);
        r.forge = Some(out("ok\n"));
        assert!(r.ok());
        r.program.expected_orphan = Some("x.expected.txt".into());
        let failure = r.marker_failure().unwrap();
        assert!(
            failure.contains("no vm-wrong or sdk-wrong marker"),
            "{failure}"
        );
        assert!(r.vm_wrong_failure(None).is_some());
        assert!(!r.ok());
    }

    #[test]
    fn the_report_rejects_an_obsolete_marker_without_dart2js() {
        // The report runs no dart2js: the checks that only need the VM
        // still make the program fail.
        let mut r = vm_wrong("TypeError\n", Some("TypeError\n"));
        r.forge = Some(out("TypeError\n"));
        assert!(r.forge_vs_reference().is_none());
        assert!(!r.ok());
        let mut r = vm_wrong("ok\n", Some("TypeError\n"));
        r.forge = Some(out("TypeError\n"));
        assert!(r.ok());
    }

    #[test]
    fn the_native_reference_is_the_expected_output() {
        // The marker says the VM violates the language: the native backend is
        // held to the language too, not to the VM.
        let mut r = vm_wrong("ok\n", Some("TypeError\n"));
        r.native = true;
        assert_eq!(*r.reference(), out("TypeError\n"));
        r.forge = Some(out("TypeError\n"));
        assert!(r.ok());
        r.forge = Some(out("ok\n"));
        assert!(!r.ok());
        // An obsolete marker fails here as well.
        r.dart = out("TypeError\n");
        r.forge = Some(out("TypeError\n"));
        assert!(!r.ok());
    }

    const SPEC: &str = "UP30, language specification, \"Type Aliases\": the alias is lost";

    fn sdk_wrong(dart: Output, ddc: Output) -> ProgramResult {
        let mut r = result(dart, ddc, false, false);
        r.program.sdk_wrong = Some(SPEC.into());
        r.program.expected = Some(out("right\n"));
        r
    }

    fn sdk_failure(r: &ProgramResult, dart2js: &Output) -> Option<String> {
        r.sdk_wrong_failure(Some(dart2js), |number| number == "UP30")
    }

    #[test]
    fn sdk_wrong_holds_when_none_of_the_three_tools_prints_the_expected_output() {
        let mut r = sdk_wrong(out("wrong\n"), out("other\n"));
        assert_eq!(sdk_failure(&r, &out("wrong\n")), None);
        assert_eq!(r.oracle_failure(), None);
        // The VM and DDC are both wrong: they are not compared.
        assert!(r.ddc_vs_dart().is_some() && r.ddc_as_declared());
        // The reference of every mode.
        assert_eq!(*r.reference(), out("right\n"));
        assert_eq!(r.production_reference().as_ref(), &out("right\n"));
        r.forge = Some(out("right\n"));
        r.production = Some(out("right\n"));
        assert!(r.ok());
        r.production = Some(out("wrong\n"));
        assert!(!r.ok());
        r.production = None;
        r.native = true;
        assert!(r.ok());
        r.forge = Some(out("wrong\n"));
        assert!(!r.ok());
        // The output of dart2wasm is no substitute for it.
        r.alternative = Some(out("wrong\n"));
        assert!(!r.ok());
    }

    #[test]
    fn sdk_wrong_accepts_tools_that_refuse_or_stop_the_valid_program() {
        let refused = output(254, "main.dart:3:4: Error: The type argument is missing.");
        let r = sdk_wrong(refused.clone(), output(255, "TypeError"));
        assert_eq!(r.oracle_failure(), None);
        assert_eq!(sdk_failure(&r, &refused), None);
    }

    #[test]
    fn sdk_wrong_fails_when_one_of_the_tools_prints_the_expected_output() {
        let (wrong, right) = (out("wrong\n"), out("right\n"));
        for (vm, dart2js, ddc, tool) in [
            (&right, &wrong, &wrong, "the VM"),
            (&wrong, &right, &wrong, "dart2js -O2"),
            (&wrong, &wrong, &right, "dartdevc"),
        ] {
            let r = sdk_wrong(vm.clone(), ddc.clone());
            let failure = sdk_failure(&r, dart2js).unwrap();
            assert!(failure.contains(&format!("{tool} prints")), "{failure}");
            assert!(
                failure.contains("change the marker to vm-wrong"),
                "{failure}"
            );
            // The report, which runs no dart2js, sees the other two.
            assert_eq!(r.marker_failure().is_some(), tool != "dart2js -O2");
        }
    }

    #[test]
    fn sdk_wrong_requires_that_the_three_tools_ran() {
        let (wrong, missing) = (out("wrong\n"), output(-1, "missing tool"));
        for (vm, dart2js, ddc) in [
            (&missing, &wrong, &wrong),
            (&wrong, &missing, &wrong),
            (&wrong, &wrong, &missing),
            (&wrong, &wrong, &output(TIMEOUT_CODE, "timeout")),
        ] {
            let r = sdk_wrong(vm.clone(), ddc.clone());
            let failure = sdk_failure(&r, dart2js).unwrap();
            assert!(failure.contains("did not run"), "{failure}");
        }
        let r = sdk_wrong(wrong.clone(), missing);
        assert!(r.oracle_failure().unwrap().starts_with("DDC"));
        assert!(
            r.sdk_wrong_failure(None, |_| true)
                .unwrap()
                .contains("not run")
        );
    }

    #[test]
    fn sdk_wrong_requires_a_registered_defect_and_the_specification() {
        let wrong = out("wrong\n");
        let mut r = sdk_wrong(wrong.clone(), wrong.clone());
        r.program.sdk_wrong = Some(SPEC.replace("UP30", "UP3"));
        let failure = sdk_failure(&r, &wrong).unwrap();
        assert!(failure.contains("UP3 is not in docs/"), "{failure}");
        r.program.sdk_wrong = Some("UP30, the three tools are wrong".into());
        assert!(r.marker_failure().unwrap().contains("cite"));
        r.program.sdk_wrong = Some("the three tools are wrong".into());
        assert!(r.marker_failure().unwrap().contains("UPnn"));
        let register = "| UP3 | row |\n### UP30\ntext UP31\n### UP902 title\n";
        assert!(is_registered(register, "UP30") && is_registered(register, "UP902"));
        assert!(!is_registered(register, "UP3") && !is_registered(register, "UP31"));
    }

    #[test]
    fn sdk_wrong_excludes_the_other_markers_and_needs_the_expected_output() {
        for other in ["vm-wrong", "ddc-wrong", "diverge-ddc"] {
            let mut r = sdk_wrong(out("wrong\n"), out("wrong\n"));
            let reason = Some("reason".to_string());
            match other {
                "vm-wrong" => r.program.vm_wrong = reason,
                "ddc-wrong" => r.program.ddc_wrong = reason,
                _ => r.program.diverge_ddc = reason,
            }
            r.forge = Some(out("right\n"));
            let failure = r.marker_failure().unwrap();
            assert!(
                failure.contains(&format!("sdk-wrong and {other}")),
                "{failure}"
            );
            assert!(!r.ok());
        }
        let mut r = sdk_wrong(out("wrong\n"), out("wrong\n"));
        r.program.expected = Some(out(""));
        let failure = r.marker_failure().unwrap();
        assert!(failure.contains("declares sdk-wrong but") && failure.contains("missing"));
    }

    fn rejection() -> Output {
        output(
            254,
            "main.dart:8:8: Error: Dart library 'dart:js_interop' is not available on this platform.\n",
        )
    }

    #[test]
    fn declared_platform_rejection_requires_a_successful_web_oracle() {
        let r = result(rejection(), output(0, ""), true, false);
        assert!(r.oracle_failure().is_none());
        assert!(
            r.ddc_vs_dart().is_some(),
            "the VM rejection remains a divergence"
        );
        for code in [-1, TIMEOUT_CODE, 1, 254] {
            let r = result(rejection(), output(code, "DDC unavailable"), true, false);
            assert!(r.oracle_failure().unwrap().starts_with("DDC"));
        }
    }

    #[test]
    fn declaration_does_not_authorize_other_vm_failures() {
        for (code, message) in [
            (-1, "Dart executable missing"),
            (TIMEOUT_CODE, "timeout"),
            (1, "Unhandled exception: broken program"),
            (254, "main.dart:3:4: Error: Expected ';' after this."),
            (
                254,
                "Error: Dart library 'dart:js_interop' is not available on this platform.",
            ),
            (
                254,
                "main.dart:0:8: Error: Dart library 'dart:js_interop' is not available on this platform.",
            ),
        ] {
            let r = result(output(code, message), output(0, ""), true, false);
            assert!(
                r.oracle_failure().unwrap().starts_with("Dart VM"),
                "{code}: {message}"
            );
        }
    }

    #[test]
    fn undeclared_and_native_platform_rejections_stay_invalid() {
        for (declared, native) in [(false, false), (false, true), (true, true)] {
            assert!(
                result(rejection(), output(0, ""), declared, native)
                    .oracle_failure()
                    .is_some()
            );
        }
        let mut negative = result(rejection(), output(0, ""), true, false);
        negative.program.compile_error = true;
        assert!(negative.oracle_failure().is_some());
    }

    #[test]
    fn shared_failures_are_not_valid_oracles() {
        let missing = output(-1, "missing tool");
        assert!(
            result(missing.clone(), missing, false, false)
                .oracle_failure()
                .is_some()
        );
        assert!(
            result(rejection(), rejection(), true, false)
                .oracle_failure()
                .is_some()
        );
        assert!(
            result(output(0, ""), output(-1, "missing DDC"), false, false)
                .oracle_failure()
                .is_some()
        );
    }

    #[test]
    fn oracle_only_report_does_not_hide_a_failed_ddc_behind_a_declared_divergence() {
        let r = result(
            rejection(),
            output(-1, "node executable missing"),
            true,
            false,
        );
        let report = crate::format_report(&[r]);
        assert!(
            report.contains(
                "ORACLE! oracle-validation (DDC exited with -1: node executable missing)"
            )
        );
        assert!(report.contains("DART!"), "the VM rejection remains visible");
    }

    #[test]
    fn declared_ddc_defect_keeps_the_oracle_valid_but_not_a_failed_vm() {
        let mut r = result(output(0, "ok\n"), output(255, "RangeError"), false, false);
        r.program.ddc_wrong = Some("wrong capture".into());
        assert!(r.oracle_failure().is_none());
        r.dart = output(255, "Unhandled exception");
        assert!(r.oracle_failure().is_some());
    }

    #[test]
    fn successful_oracles_and_normalized_negative_cases_remain_valid() {
        for native in [false, true] {
            assert!(
                result(output(0, ""), output(0, ""), false, native)
                    .oracle_failure()
                    .is_none()
            );
        }
        let normalized = crate::oracles::rejection(Some(3));
        let mut negative = result(normalized.clone(), normalized, false, false);
        negative.program.compile_error = true;
        assert!(negative.oracle_failure().is_none());
        let r = result(output(0, ""), output(0, ""), true, false);
        assert!(r.oracle_failure().is_none());
        assert!(
            r.ddc_vs_dart().is_none(),
            "stale divergence declarations still need the separate gate"
        );
    }
}
