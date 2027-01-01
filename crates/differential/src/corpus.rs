//! Enumeration of the corpus programs and reading of each one's header.
//!
//! Headers recognized in the first lines of the entry file (line comments, in
//! any order):
//!
//! * `// @dart=x.y` — the **official** language version marker: it applies
//!   to the VM, to DDC and to DartForge, with nothing of the harness in
//!   between;
//! * `// requer-dart: x.y` — the **current** version the program requires:
//!   the oracle is the smallest configured SDK with version ≥ x.y, and
//!   DartForge receives `--language-version x.y`. Without it, 3.6 (the floor;
//!   `corpus/js`);
//! * `// erro-of-compilacao` — negative program: the VM, DDC and DartForge
//!   must **reject it**, and the report compares the line of the first error;
//! * `// experiments: a,b` — `--enable-experiment=a,b` in all three;
//! * `// definicoes: a=1 b=texto` — `-Da=1 -Db=texto` in every executor, for
//!   the `fromEnvironment` constants;
//! * `// diverge-ddc: reason` — the web prints, by definition, something else;
//! * `// prod-follows-vm: reason` — with `// diverge-ddc:`, only the
//!   development profile follows DDC: the reference of the production one,
//!   whose contract is dart2js, stays the VM;
//! * `// prod-follows-dart2js: reason` — with `// diverge-ddc:`, the three
//!   official tools differ (the text of an object with the name of its class
//!   in the library of each one): the development profile follows DDC and the
//!   production one `dart2js -O1`, the level that keeps the names. Without
//!   `// diverge-ddc:`, the VM and DDC agree, and stay the reference of the
//!   development profile;
//! * `// prod-list-class: 1, 6: reason` — in these lines of the output (from 1)
//!   the production profile writes the class of a list, `JSArray<int>`, where
//!   the reference has its first `List<`. For a program that cannot follow
//!   dart2js, which differs in something else (the reason);
//! * `// vm-wrong: reason` — the VM violates the language on this program
//!   (the reason is the written argument); the reference of every mode is
//!   the versioned expected output next to the entry (`<entry
//!   stem>.expected.txt`, see [`expected_path`]), which `dart2js -O2` must
//!   print exactly and the VM must not (`verify` checks both);
//! * `// sdk-wrong: UPnn, reason` — the VM, dart2js and dartdevc all violate
//!   the language on this program, and the text of the specification alone
//!   decides (in doubt, the official tools are followed). `UPnn` is the
//!   defect's number in `docs/BUGS-DART-UPSTREAM.md`, and the reason cites
//!   the specification with the quoted title of its section
//!   ([`sdk_wrong_text_failure`]). The reference of every mode is the
//!   versioned expected output, as for `vm-wrong`; `verify` checks that none
//!   of the three tools prints it. It excludes `vm-wrong`, `ddc-wrong` and
//!   `diverge-ddc`;
//! * `// sdk-3.14: <header>` — that header, for a reference SDK of 3.14 or
//!   later only ([`read_header_for`]); its `erro-de-compilacao` is a program
//!   that the earlier compilers accept, and `vm-right` says that the VM is the
//!   reference again: the defect of the `vm-wrong` or `sdk-wrong` was fixed.
//!   `// sdk-3.14 linux: <header>` is that header on Linux only (`windows` and
//!   `macos` too), for a defect that the VM of the other systems does not have;
//! * `// diverge-hosts: reason` — the WebAssembly hosts (the browser and the
//!   executor) print, by definition of the host ABI, different things: the
//!   browser cross-check (`DARTFORGE_BROWSER`) does not apply.
//!
//! A `PENDENTES` file in the corpus directory lists (one per line) the
//! programs of features not implemented yet: they fail without failing the
//! run, and passing without leaving the list fails it (the list only shrinks).

use std::path::{Path, PathBuf};

use dartforge_frontend::LanguageVersion;

use crate::Output;

/// A corpus program: a standalone `x.dart` or a directory with `main.dart`.
#[derive(Debug, Clone)]
pub struct Program {
    /// Display name (`01_print`, `113_imports_prefixo`).
    pub name: String,
    /// File with `main`.
    pub entry: PathBuf,
    /// Alternative entry for DartForge only; the VM and DDC keep `entry`.
    pub forge_entry: Option<PathBuf>,
    /// Every `.dart` that makes up the program (entry included), for the cache hash.
    pub files: Vec<PathBuf>,
    /// Reason declared in the header (`// diverge-ddc: …`) when the program,
    /// by definition, prints different things on the VM and on the web.
    pub diverge_ddc: Option<String>,
    /// Reason declared in the header (`// prod-follows-vm: …`) when the
    /// declared divergence is not of the production profile.
    pub prod_follows_vm: Option<String>,
    /// Reason declared in the header (`// prod-follows-dart2js: …`) when the
    /// production profile answers to dart2js, which differs from DDC and the VM.
    pub prod_follows_dart2js: Option<String>,
    /// `// prod-list-class: 1, 6: …`: the lines of the output with the class of a list.
    pub prod_list_class: Vec<usize>,
    /// Reason declared in the header (`// diverge-hosts: …`) when the browser
    /// and the executor print different things by definition.
    pub diverge_hosts: Option<String>,
    /// Reason declared in the header (`// ddc-wrong: …`) when `dartdevc` has a
    /// known defect on the program (it prints something else or throws) and the VM
    /// is right: the reference stays the VM, and DDC's failure does not invalidate
    /// the oracle — the harness checks that the defect still happens.
    pub ddc_wrong: Option<String>,
    /// Reason declared in the header (`// vm-wrong: …`) when the VM violates
    /// the language on the program: [`Program::expected`] is the reference.
    pub vm_wrong: Option<String>,
    /// Text declared in the header (`// sdk-wrong: UPnn, …`) when the VM,
    /// dart2js and dartdevc all violate the language on the program:
    /// [`Program::expected`] is the reference.
    pub sdk_wrong: Option<String>,
    /// With `vm_wrong` or `sdk_wrong`: the versioned expected output
    /// ([`expected_path`]), exit code 0 and no stderr. A missing file gives an
    /// empty stdout, which no executor matches.
    pub expected: Option<Output>,
    /// An expected output file the harness does not read: the header has no
    /// `// vm-wrong:` nor `// sdk-wrong:`, or the file has another name than
    /// [`expected_path`]
    /// (`dir/<dir>.expected.txt`, or `<dir>.expected.txt` next to the
    /// directory). The harness reports it as an error.
    pub expected_orphan: Option<PathBuf>,
    /// `// requer-dart: x.y`: the current version the program runs in (3.6 without the header).
    pub requires: LanguageVersion,
    /// The entry's `// @dart=x.y`, when present.
    pub marker: Option<LanguageVersion>,
    /// `// erro-of-compilacao`: the program must be rejected.
    pub compile_error: bool,
    /// `// experiments: a,b`.
    pub experiments: Vec<String>,
    /// `// definicoes: a=1 b=x`: the `-D` of every executor.
    pub defines: Vec<String>,
    /// Listed in `PENDENTES`: a feature not implemented in DartForge yet.
    pub pending: bool,
}

/// What a program's header declares.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Header {
    pub diverge_ddc: Option<String>,
    /// Reason declared in the header (`// prod-follows-vm: …`) when the
    /// declared divergence is not of the production profile.
    pub prod_follows_vm: Option<String>,
    /// Reason declared in the header (`// prod-follows-dart2js: …`).
    pub prod_follows_dart2js: Option<String>,
    pub prod_list_class: Vec<usize>,
    pub diverge_hosts: Option<String>,
    pub ddc_wrong: Option<String>,
    pub vm_wrong: Option<String>,
    pub sdk_wrong: Option<String>,
    pub requires: Option<LanguageVersion>,
    pub compile_error: bool,
    pub experiments: Vec<String>,
    pub defines: Vec<String>,
    /// `// sdk-3.14: vm-wrong: …` with an older reference SDK, or `// sdk-3.14:
    /// vm-right` with a later one: the program has an expected output, which this
    /// SDK does not read.
    pub expected_later: bool,
}

/// The expected output of a `// vm-wrong:` or `// sdk-wrong:` program: next to
/// the entry, with its stem (`374_x.dart` → `374_x.expected.txt`, `dir/main.dart` →
/// `dir/main.expected.txt`).
pub fn expected_path(entry: &Path) -> PathBuf {
    let stem = entry
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    entry.with_file_name(format!("{stem}.expected.txt"))
}

/// The number of the official defect that starts the text of `// sdk-wrong:`
/// (`UP30` of `UP30, …`).
pub fn upstream_number(text: &str) -> Option<&str> {
    let (number, _) = text.split_once(',')?;
    let digits = number.strip_prefix("UP")?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then_some(number)
}

/// Why the text of a `// sdk-wrong:` marker is not complete, if it is not: it
/// starts with the number of the official defect and cites the language
/// specification with the title of a section between double quotes.
pub fn sdk_wrong_text_failure(text: &str) -> Option<&'static str> {
    if upstream_number(text).is_none() {
        return Some("its text does not start with the number of the official defect (`UPnn, `)");
    }
    let cites = text.contains("specification")
        && text
            .split('"')
            .skip(1)
            .step_by(2)
            .any(|title| !title.trim().is_empty())
        && text.matches('"').count() >= 2;
    if !cites {
        return Some(
            "its text does not cite the language specification with the quoted title of a section",
        );
    }
    None
}

/// Reads the harness headers in the first lines of the file, for the floor SDK.
pub fn read_header(source: &str) -> Header {
    read_header_for(source, LanguageVersion::FLOOR)
}

/// Reads the harness headers for the reference SDK `sdk`. `// sdk-3.14: <header>`
/// is a header that only an SDK of that version or later reads; one about the
/// reference (`diverge-ddc`, `ddc-wrong`, `vm-wrong`, `sdk-wrong`, `vm-right`) then
/// takes the place of those without a version. With a system after the version
/// (`// sdk-3.14 linux:`), only on that one.
pub fn read_header_for(source: &str, sdk: LanguageVersion) -> Header {
    read_header_on(source, sdk, std::env::consts::OS)
}

fn read_header_on(source: &str, sdk: LanguageVersion, system: &str) -> Header {
    let mut c = Header::default();
    let mut lines: Vec<&str> = Vec::new();
    let mut later: Vec<&str> = Vec::new();
    for l in source.lines().take(20) {
        // A byte order mark before the first line's comment is not text.
        let Some(rest) = l.trim().trim_start_matches('\u{feff}').strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let versioned = (rest.strip_prefix("sdk-"))
            .and_then(|r| r.split_once(':'))
            .and_then(|(when, header)| {
                let (v, on) = when.split_once(' ').unwrap_or((when, system));
                let v = LanguageVersion::parse(v)?;
                Some((v <= sdk && on.trim() == system, header.trim_start()))
            });
        match versioned {
            Some((true, header)) => later.push(header),
            Some((_, header)) => {
                c.expected_later |=
                    header.starts_with("vm-wrong:") || header.starts_with("sdk-wrong:");
            }
            None => lines.push(rest),
        }
    }
    let of_reference = |l: &&str| {
        ["diverge-ddc:", "ddc-wrong:", "vm-wrong:", "sdk-wrong:"]
            .iter()
            .any(|h| l.starts_with(h))
            || l.trim_end() == "vm-right"
    };
    c.expected_later |= later.iter().any(|l| l.trim_end() == "vm-right");
    if later.iter().any(|l| of_reference(&l)) {
        lines.retain(|l| !of_reference(&l));
    }
    lines.extend(later);
    for rest in lines {
        if let Some(m) = rest.strip_prefix("diverge-ddc:") {
            c.diverge_ddc.get_or_insert_with(|| m.trim().to_string());
        } else if let Some(m) = rest.strip_prefix("prod-follows-vm:") {
            c.prod_follows_vm
                .get_or_insert_with(|| m.trim().to_string());
        } else if let Some(m) = rest.strip_prefix("prod-follows-dart2js:") {
            c.prod_follows_dart2js
                .get_or_insert_with(|| m.trim().to_string());
        } else if let Some(m) = rest.strip_prefix("prod-list-class:") {
            let lines = m.split_once(':').map_or("", |(lines, _)| lines);
            c.prod_list_class = lines
                .split(',')
                .filter_map(|n| n.trim().parse().ok())
                .collect();
        } else if let Some(m) = rest.strip_prefix("diverge-hosts:") {
            c.diverge_hosts.get_or_insert_with(|| m.trim().to_string());
        } else if let Some(m) = rest.strip_prefix("ddc-wrong:") {
            c.ddc_wrong.get_or_insert_with(|| m.trim().to_string());
        } else if let Some(m) = rest.strip_prefix("vm-wrong:") {
            c.vm_wrong.get_or_insert_with(|| m.trim().to_string());
        } else if let Some(m) = rest.strip_prefix("sdk-wrong:") {
            c.sdk_wrong.get_or_insert_with(|| m.trim().to_string());
        } else if let Some(v) = rest.strip_prefix("requer-dart:") {
            c.requires = c.requires.or(LanguageVersion::parse(v));
        } else if rest.trim_end() == "erro-de-compilacao" {
            c.compile_error = true;
        } else if let Some(d) = rest.strip_prefix("definicoes:") {
            c.defines.extend(d.split_whitespace().map(str::to_string));
        } else if let Some(e) = rest.strip_prefix("experimentos:") {
            c.experiments.extend(
                e.split(',')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                    .map(str::to_string),
            );
        }
    }
    c
}

impl Program {
    /// A program with the headers read from `entry`.
    pub fn new(name: String, entry: PathBuf, files: Vec<PathBuf>) -> Program {
        Self::for_sdk(name, entry, files, LanguageVersion::FLOOR)
    }

    /// The same program with the headers the reference SDK `sdk` reads
    /// ([`read_header_for`]).
    #[must_use]
    pub fn with_sdk(self, sdk: LanguageVersion) -> Program {
        Program {
            pending: self.pending,
            ..Self::for_sdk(self.name, self.entry, self.files, sdk)
        }
    }

    fn for_sdk(name: String, entry: PathBuf, files: Vec<PathBuf>, sdk: LanguageVersion) -> Program {
        let source = std::fs::read_to_string(&entry).unwrap_or_default();
        let c = read_header_for(&source, sdk);
        let forge_entry = entry.parent().and_then(|dir| {
            let manifest = std::fs::read_to_string(dir.join("dartforge-entrada.txt")).ok()?;
            let rel = manifest
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && !l.starts_with('#'))?;
            Some(dir.join(rel))
        });
        let canonical = expected_path(&entry);
        let mut candidates = vec![canonical.clone()];
        if entry.file_name().is_some_and(|f| f == "main.dart")
            && let Some(dir) = entry.parent()
        {
            let file = format!("{name}.expected.txt");
            candidates.push(dir.join(&file));
            if let Some(up) = dir.parent() {
                candidates.push(up.join(&file));
            }
        }
        let has_expected = c.vm_wrong.is_some() || c.sdk_wrong.is_some();
        let expected_orphan = candidates
            .into_iter()
            .find(|p| p.is_file() && (!has_expected && !c.expected_later || *p != canonical));
        let expected = has_expected.then(|| Output {
            stdout: std::fs::read_to_string(expected_path(&entry))
                .unwrap_or_default()
                .replace("\r\n", "\n"),
            stderr: String::new(),
            code: 0,
        });
        Program {
            name,
            entry,
            forge_entry,
            files,
            diverge_ddc: c.diverge_ddc,
            prod_follows_vm: c.prod_follows_vm,
            prod_follows_dart2js: c.prod_follows_dart2js,
            prod_list_class: c.prod_list_class,
            diverge_hosts: c.diverge_hosts,
            ddc_wrong: c.ddc_wrong,
            vm_wrong: c.vm_wrong,
            sdk_wrong: c.sdk_wrong,
            expected,
            expected_orphan,
            requires: c.requires.unwrap_or(LanguageVersion::FLOOR),
            marker: dartforge_frontend::features::version_marker(&source).map(|m| m.0),
            compile_error: c.compile_error,
            experiments: c.experiments,
            defines: c.defines,
            pending: false,
        }
    }

    /// Synthetic program, without a file (harness tests).
    pub fn test(name: &str) -> Program {
        Program {
            name: name.to_string(),
            entry: PathBuf::from("x.dart"),
            forge_entry: None,
            files: vec![],
            diverge_ddc: None,
            prod_follows_vm: None,
            prod_follows_dart2js: None,
            prod_list_class: vec![],
            diverge_hosts: None,
            ddc_wrong: None,
            vm_wrong: None,
            sdk_wrong: None,
            expected: None,
            expected_orphan: None,
            requires: LanguageVersion::FLOOR,
            marker: None,
            compile_error: false,
            experiments: vec![],
            defines: vec![],
            pending: false,
        }
    }

    /// Concatenated contents of all the files (basis of the cache hash), and
    /// the definitions, which change what the program prints.
    pub fn contents(&self) -> Vec<u8> {
        let mut v = self.defines.join("\n").into_bytes();
        for a in &self.files {
            v.extend_from_slice(a.to_string_lossy().as_bytes());
            v.push(0);
            v.extend(std::fs::read(a).unwrap_or_default());
            v.push(0);
        }
        v
    }

    /// The program's directory (where `dart run` and `dartdevc` are run).
    pub fn dir(&self) -> &Path {
        self.entry.parent().unwrap_or(Path::new("."))
    }

    /// The materialized copy feeds only the DartForge backends.
    pub fn dartforge_entry(&self) -> &Path {
        self.forge_entry.as_deref().unwrap_or(&self.entry)
    }

    pub fn dartforge_dir(&self) -> &Path {
        self.dartforge_entry().parent().unwrap_or(Path::new("."))
    }

    /// Reference for DartForge: the VM, except when the header declares a
    /// divergence — then the reference is DDC, because the web is the real
    /// target.
    pub fn reference_is_ddc(&self) -> bool {
        self.diverge_ddc.is_some()
    }

    /// DDC is expected to differ from the VM: a declared web divergence or a known
    /// DDC defect.
    pub fn expects_ddc_difference(&self) -> bool {
        self.diverge_ddc.is_some() || self.ddc_wrong.is_some()
    }

    /// The name of the header that makes [`Program::expected`] the reference.
    pub fn expected_marker(&self) -> Option<&'static str> {
        if self.sdk_wrong.is_some() {
            Some("sdk-wrong")
        } else {
            self.vm_wrong.as_ref().map(|_| "vm-wrong")
        }
    }
}

/// Reads the `// diverge-ddc: reason` marker in the first lines of the file.
pub fn read_diverge_ddc(source: &str) -> Option<String> {
    read_header(source).diverge_ddc
}

/// The names listed in `<dir>/PENDENTES` (empty lines and `#` comments ignored).
pub fn read_pending(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("PENDENTES"))
        .unwrap_or_default()
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Lists the programs in `dir`: direct `*.dart` files and subdirectories with
/// `main.dart`, in alphabetical order. An optional filter selects by a
/// substring of the name.
pub fn list(dir: &Path, filter: Option<&str>) -> Vec<Program> {
    let mut programs = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return programs;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_file() && p.extension().is_some_and(|e| e == "dart") {
            let name = p.file_stem().unwrap().to_string_lossy().into_owned();
            programs.push(Program::new(name, p.clone(), vec![p]));
        } else if p.is_dir() {
            let entry = p.join("main.dart");
            if !entry.is_file() {
                continue;
            }
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let mut files = vec![entry.clone()];
            collect_dart_files(&p, &mut files);
            files.sort();
            files.dedup();
            programs.push(Program::new(name, entry, files));
        }
    }
    let pending = read_pending(dir);
    for p in &mut programs {
        p.pending = pending.contains(&p.name);
    }
    if let Some(f) = filter {
        programs.retain(|p| p.name.contains(f));
    }
    // Numeric order by the prefix (`10_` before `100_`), then by name.
    programs.sort_by(|a, b| {
        number_prefix(&a.name)
            .cmp(&number_prefix(&b.name))
            .then_with(|| a.name.cmp(&b.name))
    });
    programs
}

/// Parses `K/N` (shard K of N, counted from 1) — the argument of `--shard`.
pub fn parse_shard(text: &str) -> Result<(usize, usize), String> {
    let error = || format!("--shard expects K/N with 1 <= K <= N, got `{text}`");
    let (k, n) = text.split_once('/').ok_or_else(error)?;
    let k: usize = k.trim().parse().map_err(|_| error())?;
    let n: usize = n.trim().parse().map_err(|_| error())?;
    if n == 0 || k == 0 || k > n {
        return Err(error());
    }
    Ok((k, n))
}

/// Shard `k` of `n` of the list (already in [`list`] order): the programs at
/// index `i` with `i % n == k - 1`.
///
/// Partitioning by remainder, and not by contiguous blocks, because a
/// program's cost follows its theme (the numeric prefix): blocks would give
/// one shard all of `async` and another only literals. The `n` shards cover
/// the list without repeating any program, and each one keeps the original
/// order — which is what lets CI run the native corpus on `n` machines and
/// add up the reports.
pub fn shard(programs: Vec<Program>, k: usize, n: usize) -> Vec<Program> {
    assert!(n > 0 && (1..=n).contains(&k), "invalid shard {k}/{n}");
    programs
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % n == k - 1)
        .map(|(_, p)| p)
        .collect()
}

fn number_prefix(name: &str) -> u32 {
    name.chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(u32::MAX)
}

/// The sources under `dir`: the `.dart` files, and the files without an
/// extension, which a program may import (`import 'rti';`).
fn collect_dart_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_dart_files(&p, out);
        } else if p
            .extension()
            .map_or(!hidden(&p), |extension| extension == "dart")
        {
            out.push(p);
        }
    }
}

/// `.gitignore`, `.DS_Store`: never a library.
fn hidden(p: &Path) -> bool {
    p.file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
}

/// A program's theme by the numeric prefix of its name (organizes
/// CONTRATO-DDC.md). The titles are the text of that Portuguese document and
/// stay as they are.
pub fn theme(name: &str) -> &'static str {
    match number_prefix(name) {
        0..=9 => "Literais e strings",
        10..=19 => "Aritmética int/double",
        20..=29 => "Controle de fluxo",
        30..=39 => "Funções e closures",
        40..=59 => "Classes",
        60..=69 => "Coleções e Iterable",
        70..=79 => "Exceções",
        80..=89 => "async/await, Future e Stream",
        90..=99 => "dynamic, cascatas e null-aware",
        100..=109 => "Records e padrões",
        110..=119 => "Extensions, typedef e bibliotecas",
        120..=139 => "Bibliotecas do SDK",
        140..=299 => "Convertidos dos fixtures antigos",
        _ => "Outros",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diverge_header() {
        assert_eq!(
            read_diverge_ddc("// diverge-ddc: 64-bit int\nvoid main() {}"),
            Some("64-bit int".into())
        );
        assert_eq!(read_diverge_ddc("void main() {}"), None);
    }

    #[test]
    fn production_reference_header() {
        let h = read_header("// diverge-ddc: a\n// prod-follows-dart2js: b\nvoid main() {}");
        assert_eq!(h.diverge_ddc, Some("a".into()));
        assert_eq!(h.prod_follows_dart2js, Some("b".into()));
        assert_eq!(h.prod_follows_vm, None);
        assert_eq!(h.prod_list_class, Vec::<usize>::new());
        let h = read_header("// prod-list-class: 1, 11: the names of dart2js\n");
        assert_eq!(h.prod_list_class, vec![1, 11]);
    }

    #[test]
    fn ddc_defect_header() {
        let h = read_header("// ddc-wrong: wrong capture\nvoid main() {}");
        assert_eq!(h.ddc_wrong, Some("wrong capture".into()));
        assert_eq!(h.diverge_ddc, None);
    }

    #[test]
    fn vm_defect_header_and_expected_output_path() {
        let h = read_header("// vm-wrong: unchecked covariant write\nvoid main() {}");
        assert_eq!(h.vm_wrong, Some("unchecked covariant write".into()));
        assert_eq!(h.ddc_wrong, None);
        assert_eq!(
            expected_path(Path::new("corpus/js/374_x.dart")),
            Path::new("corpus/js/374_x.expected.txt")
        );
        assert_eq!(
            expected_path(Path::new("corpus/js/119b/main.dart")),
            Path::new("corpus/js/119b/main.expected.txt")
        );
        // Without the marker there is no expected output, whatever is on disk.
        assert_eq!(Program::test("x").expected, None);
        // A byte order mark before the marker does not hide it.
        let h = read_header("\u{feff}// vm-wrong: with a BOM\nvoid main() {}");
        assert_eq!(h.vm_wrong, Some("with a BOM".into()));
    }

    #[test]
    fn sdk_defect_header() {
        let line = "UP30, language specification, \"Redirecting Factory Constructors\": the alias";
        let h = read_header(&format!("// sdk-wrong: {line}\nvoid main() {{}}"));
        assert_eq!(h.sdk_wrong.as_deref(), Some(line));
        assert_eq!((h.vm_wrong, h.ddc_wrong, h.diverge_ddc), (None, None, None));
        assert_eq!(upstream_number(line), Some("UP30"));
        assert_eq!(sdk_wrong_text_failure(line), None);
        for text in [
            "",
            "the language specification, \"Types\"",
            "UP, language specification, \"Types\"",
            "UP3x, language specification, \"Types\"",
            "UP30 language specification \"Types\"",
        ] {
            assert!(sdk_wrong_text_failure(text).unwrap().contains("UPnn"));
        }
        for text in [
            "UP30, the three tools are wrong",
            "UP30, the language specification",
            "UP30, language specification, \"\"",
            "UP30, language specification, \"Types",
            "UP30, see \"Types\"",
        ] {
            assert!(sdk_wrong_text_failure(text).unwrap().contains("cite"));
        }
    }

    /// An expected output under another name than [`expected_path`], or one
    /// without the marker, is reported, not silently ignored.
    #[test]
    fn misplaced_and_orphan_expected_outputs() {
        let root = std::env::temp_dir().join(format!("dartforge-expected-{}", std::process::id()));
        let dir = root.join("9_x");
        std::fs::create_dir_all(&dir).unwrap();
        let entry = dir.join("main.dart");
        std::fs::write(&entry, "// vm-wrong: reason\nvoid main() {}\n").unwrap();
        let load = || Program::new("9_x".into(), entry.clone(), vec![entry.clone()]);
        assert_eq!(load().expected_orphan, None);
        // Next to the directory instead of `main.expected.txt`.
        std::fs::write(root.join("9_x.expected.txt"), "TypeError\n").unwrap();
        assert_eq!(load().expected_orphan, Some(root.join("9_x.expected.txt")));
        std::fs::remove_file(root.join("9_x.expected.txt")).unwrap();
        // Inside the directory with the directory's name.
        std::fs::write(dir.join("9_x.expected.txt"), "TypeError\n").unwrap();
        assert_eq!(load().expected_orphan, Some(dir.join("9_x.expected.txt")));
        std::fs::remove_file(dir.join("9_x.expected.txt")).unwrap();
        // The right name, read, with the marker; without it, an orphan.
        std::fs::write(dir.join("main.expected.txt"), "TypeError\r\n").unwrap();
        let p = load();
        assert_eq!(p.expected_orphan, None);
        assert_eq!(p.expected.unwrap().stdout, "TypeError\n");
        std::fs::write(&entry, "// sdk-wrong: UP30, reason\nvoid main() {}\n").unwrap();
        let p = load();
        assert_eq!(p.expected_marker(), Some("sdk-wrong"));
        assert_eq!(p.expected_orphan, None);
        assert_eq!(p.expected.unwrap().stdout, "TypeError\n");
        std::fs::write(&entry, "void main() {}\n").unwrap();
        let p = load();
        assert_eq!(p.expected_orphan, Some(dir.join("main.expected.txt")));
        assert_eq!(p.expected, None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn version_negative_and_experiment_headers() {
        let c = read_header(
            "// @dart=3.6\n// requer-dart: 3.13\n// erro-de-compilacao\n// experimentos: macros, augmentations\nvoid main() {}",
        );
        assert_eq!(c.requires, Some(LanguageVersion::new(3, 13)));
        assert!(c.compile_error);
        assert_eq!(
            c.experiments,
            vec!["macros".to_string(), "augmentations".to_string()]
        );
        assert_eq!(c.diverge_ddc, None);
        assert_eq!(read_header("void main() {}"), Header::default());
        assert_eq!(
            read_header("// definicoes: a=1  b=texto\nvoid main() {}").defines,
            ["a=1", "b=texto"]
        );
    }

    #[test]
    fn a_header_of_a_later_sdk() {
        let source = "// ddc-wrong: a stub\n// sdk-3.14: vm-wrong: no check\n// sdk-3.14: erro-de-compilacao\nvoid main() {}";
        let old = read_header(source);
        assert_eq!(old.ddc_wrong, Some("a stub".into()));
        assert_eq!((old.vm_wrong, old.compile_error), (None, false));
        assert!(old.expected_later);
        for v in [14, 15] {
            let new = read_header_for(source, LanguageVersion::new(3, v));
            assert_eq!(new.ddc_wrong, None);
            assert_eq!(new.vm_wrong, Some("no check".into()));
            assert!(new.compile_error && !new.expected_later);
        }
    }

    /// A defect of one system: elsewhere the VM is the reference, and the expected
    /// output next to the program is not an orphan.
    #[test]
    fn a_header_of_a_later_sdk_on_one_system() {
        let source = "// sdk-3.14 linux: vm-wrong: never ends\nvoid main() {}";
        let (old, new) = (LanguageVersion::FLOOR, LanguageVersion::new(3, 14));
        let here = read_header_on(source, new, "linux");
        assert_eq!(here.vm_wrong, Some("never ends".into()));
        assert!(!here.expected_later);
        for other in [
            read_header_on(source, new, "macos"),
            read_header_on(source, old, "linux"),
        ] {
            assert_eq!(other.vm_wrong, None);
            assert!(other.expected_later);
        }
    }

    #[test]
    fn a_defect_that_a_later_sdk_fixed() {
        let source = "// sdk-wrong: UP1, a section\n// sdk-3.14: vm-right\nvoid main() {}";
        let old = read_header(source);
        assert_eq!(old.sdk_wrong, Some("UP1, a section".into()));
        assert!(!old.expected_later);
        let new = read_header_for(source, LanguageVersion::new(3, 14));
        assert_eq!((new.sdk_wrong, new.vm_wrong), (None, None));
        assert!(new.expected_later);
    }

    #[test]
    fn themes() {
        assert_eq!(theme("01_print"), "Literais e strings");
        assert_eq!(theme("113_imports"), "Extensions, typedef e bibliotecas");
        assert_eq!(theme("abc"), "Outros");
    }

    #[test]
    fn shards_partition_the_corpus() {
        let p = |name: String| Program::test(&name);
        let all: Vec<Program> = (0..23).map(|i| p(format!("{i:02}_x"))).collect();
        let n = 4;
        let mut seen: Vec<String> = Vec::new();
        for k in 1..=n {
            let f = shard(all.clone(), k, n);
            // Order preserved and balanced sizes (23 = 6 + 6 + 6 + 5).
            assert!(f.windows(2).all(|w| w[0].name < w[1].name));
            assert!(f.len() == 5 || f.len() == 6, "shard {k}: {}", f.len());
            seen.extend(f.into_iter().map(|p| p.name));
        }
        seen.sort();
        let expected: Vec<String> = all.iter().map(|p| p.name.clone()).collect();
        assert_eq!(
            seen, expected,
            "the union of the shards is the corpus, without repetition"
        );
        assert_eq!(shard(all.clone(), 1, 1).len(), 23);
        assert_eq!(shard(all, 2, 4)[0].name, "01_x");
    }

    #[test]
    fn shard_argument() {
        assert_eq!(parse_shard("3/8"), Ok((3, 8)));
        assert!(parse_shard("0/8").is_err());
        assert!(parse_shard("9/8").is_err());
        assert!(parse_shard("1/0").is_err());
        assert!(parse_shard("3").is_err());
        assert!(parse_shard("a/b").is_err());
    }
}
