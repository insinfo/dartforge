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
    ///     production: None, production_vm: None, jit: None, alternative: None };
    /// assert!(result.oracle_failure().is_none());
    /// ```
    pub fn oracle_failure(&self) -> Option<String> {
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
    /// The checks of the `// vm-wrong:` marker that need no other executor
    /// than the VM, which every mode runs (the report applies them too): an
    /// expected output file without the marker, a missing or empty expected
    /// output, or a VM that prints it (the marker is obsolete). `None` when
    /// none fails, and for a program with neither marker nor file.
    pub fn vm_wrong_marker_failure(&self) -> Option<String> {
        let path = || crate::corpus::expected_path(&self.program.entry);
        if let Some(orphan) = &self.program.expected_orphan {
            return Some(if self.program.vm_wrong.is_none() {
                format!(
                    "{} exists but the header has no vm-wrong marker",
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
        self.program.vm_wrong.as_ref()?;
        let expected = match &self.program.expected {
            Some(e) if !e.stdout.is_empty() => e,
            _ => {
                return Some(format!(
                    "declares vm-wrong but {} is missing or empty",
                    path().display()
                ));
            }
        };
        if crate::report::compare(expected, &self.dart).is_none() {
            return Some(
                "declares vm-wrong but the VM prints the expected output (obsolete marker)"
                    .to_string(),
            );
        }
        None
    }

    /// Why the `// vm-wrong:` marker of the program does not hold, if it
    /// does not: one of [`ProgramResult::vm_wrong_marker_failure`], or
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
    ///     forge: None, native: false, production: None, production_vm: None,
    ///     jit: None, alternative: None };
    /// assert!(result.vm_wrong_failure(Some(&out("TypeError\n"))).is_none());
    /// ```
    pub fn vm_wrong_failure(&self, dart2js: Option<&Output>) -> Option<String> {
        if let Some(failure) = self.vm_wrong_marker_failure() {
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

/// Runs `dart2js -O2` on a `// vm-wrong:` program and returns why its marker
/// does not hold ([`ProgramResult::vm_wrong_failure`]); `None` without the
/// marker.
pub fn check_vm_wrong(env: &crate::Environment, r: &ProgramResult) -> Option<String> {
    if let Some(failure) = r.vm_wrong_marker_failure() {
        return Some(failure);
    }
    r.program.vm_wrong.as_ref()?;
    let d = crate::oracles::dart2js_oracle(env, &r.program, &env.output_dir("dart2js", &r.program));
    r.vm_wrong_failure(Some(&d))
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
            production_vm: None,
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
    fn vm_wrong_holds_when_dart2js_prints_the_expected_output_and_the_vm_does_not() {
        let r = vm_wrong("ok\n", Some("TypeError\n"));
        assert_eq!(r.vm_wrong_failure(Some(&out("TypeError\n"))), None);
        assert_eq!(r.reference(), &out("TypeError\n"));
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
        assert_eq!(r.vm_wrong_marker_failure(), None);
    }

    #[test]
    fn an_expected_output_without_the_marker_fails() {
        let mut r = result(out("ok\n"), out("ok\n"), false, false);
        r.forge = Some(out("ok\n"));
        assert!(r.ok());
        r.program.expected_orphan = Some("x.expected.txt".into());
        let failure = r.vm_wrong_marker_failure().unwrap();
        assert!(failure.contains("no vm-wrong marker"), "{failure}");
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
        assert_eq!(r.reference(), &out("TypeError\n"));
        r.forge = Some(out("TypeError\n"));
        assert!(r.ok());
        r.forge = Some(out("ok\n"));
        assert!(!r.ok());
        // An obsolete marker fails here as well.
        r.dart = out("TypeError\n");
        r.forge = Some(out("TypeError\n"));
        assert!(!r.ok());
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
