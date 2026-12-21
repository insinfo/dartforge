//! Compares the generator with the `.ngx.dart` files that `ngx build` wrote.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use dartforge_ngx_generator::emit::{Compiler, Outcome};
use dartforge_ngx_generator::paths::{canonical, file_uri};
use dartforge_ngx_generator::program::discover_sources;

const USAGE: &str = "Usage: ngx_compare [options] <package directory>...

Generates the .ngx.dart files of each package in memory and compares them with
the files on disk, which `ngx build` must have written before.

  --all          also list the identical libraries
  --summary      only print the totals
  --warnings     also list the warnings of the generated libraries
  --sass         compile Sass, which is not proven equal to the official one
  --maps         also compare the template maps (.dart_tool/ngx/template_maps)
  -c NAME[,NAME] apply the configurations of ngx.json, as `ngx build -c`
  --filter TEXT  only check sources whose path contains TEXT
  --time N       also measure the generator: best of N runs, without comparing
  --jobs N       threads of the measured runs (default 1)";

enum Verdict {
    Identical,
    Different(String),
    Refused(Vec<String>),
}

struct Options {
    all: bool,
    summary: bool,
    warnings: bool,
    sass: bool,
    maps: bool,
    configurations: Vec<String>,
    filter: Option<String>,
    runs: usize,
    jobs: usize,
    roots: Vec<PathBuf>,
}

fn options() -> Option<Options> {
    let mut o = Options {
        all: false,
        summary: false,
        warnings: false,
        sass: false,
        maps: false,
        configurations: Vec::new(),
        filter: None,
        runs: 0,
        jobs: 1,
        roots: Vec::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--all" => o.all = true,
            "--summary" => o.summary = true,
            "--warnings" => o.warnings = true,
            "--sass" => o.sass = true,
            "--maps" => o.maps = true,
            "-c" | "--configuration" => {
                let value = args.next()?;
                o.configurations.extend(
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                        .map(str::to_string),
                );
            }
            "--filter" => o.filter = Some(args.next()?),
            "--time" => o.runs = args.next()?.parse().ok()?,
            "--jobs" => o.jobs = args.next()?.parse().ok().filter(|n| *n > 0)?,
            a if a.starts_with('-') => return None,
            root => o.roots.push(PathBuf::from(root)),
        }
    }
    (!o.roots.is_empty()).then_some(o)
}

fn open(root: &Path, sass: bool, configurations: &[String]) -> Result<Compiler, String> {
    let mut c = Compiler::open_with(root, configurations).map_err(|e| e.0)?;
    if sass {
        c.allow_sass();
    }
    Ok(c)
}

fn first_difference(expected: &str, actual: &str) -> String {
    let (mut e, mut a) = (expected.lines(), actual.lines());
    for line in 1.. {
        match (e.next(), a.next()) {
            (None, None) => break,
            (x, y) if x == y => {}
            (x, y) => {
                let text = |l: Option<&str>| l.unwrap_or("<end of file>").to_string();
                return format!(
                    "line {line}\n      expected: {}\n      actual:   {}",
                    text(x),
                    text(y)
                );
            }
        }
    }
    "line endings".to_string()
}

/// The library of a source file, as its path and `file:` URI.
fn uri(path: &Path) -> String {
    file_uri(path)
}

/// The first span that differs between two template maps, or what else does.
fn map_difference(expected: &[u8], actual: &[u8]) -> String {
    use dartforge_ngx_generator::template_maps::describe_encoded;
    let (Some(e), Some(a)) = (describe_encoded(expected), describe_encoded(actual)) else {
        return "template map: not a map".to_string();
    };
    let (e, a): (Vec<&str>, Vec<&str>) = (e.lines().collect(), a.lines().collect());
    for i in 0..e.len().max(a.len()) {
        if e.get(i) != a.get(i) {
            let line = |l: Option<&&str>| l.map_or("<end>".to_string(), ToString::to_string);
            return format!(
                "template map, entry {i} of {}/{}\n      expected: {}\n      actual:   {}",
                e.len(),
                a.len(),
                line(e.get(i)),
                line(a.get(i))
            );
        }
    }
    "template map: sources".to_string()
}

fn verdict(outcome: Outcome, source: &Path, map: Option<&Path>) -> Option<Verdict> {
    if let (Some(map), Outcome::Generated { template_map, .. }) = (map, &outcome)
        && let Some(expected) =
            Some(std::fs::read(map).unwrap_or_default()).filter(|e| e != template_map)
    {
        let main = std::fs::read_to_string(source.with_extension("ngx.dart")).ok();
        if let Outcome::Generated { text, .. } = &outcome
            && main.as_deref() == Some(text.as_str())
        {
            return Some(Verdict::Different(map_difference(&expected, template_map)));
        }
    }
    let expected = std::fs::read_to_string(source.with_extension("ngx.dart")).ok();
    Some(match (outcome, expected) {
        (Outcome::Nothing(_), None) => return None,
        (Outcome::Nothing(_), Some(_)) => Verdict::Different("nothing was generated".to_string()),
        (Outcome::Generated { .. }, None) => {
            Verdict::Different("the official compiler generates nothing".to_string())
        }
        (Outcome::Generated { text, .. }, Some(expected)) if text != expected => {
            Verdict::Different(first_difference(&expected, &text))
        }
        (Outcome::Generated { companion, .. }, Some(_)) => {
            let expected = std::fs::read_to_string(source.with_extension("template.dart")).ok();
            if companion == expected {
                Verdict::Identical
            } else {
                Verdict::Different(format!(
                    ".template.dart, {}",
                    first_difference(
                        &expected.unwrap_or_default(),
                        &companion.unwrap_or_default()
                    )
                ))
            }
        }
        (Outcome::Refused(problems), _) => {
            Verdict::Refused(problems.iter().map(ToString::to_string).collect())
        }
    })
}

fn compare(
    root: &Path,
    o: &Options,
    features: &mut BTreeMap<String, usize>,
) -> Result<[usize; 3], String> {
    let c = open(root, o.sass, &o.configurations)?;
    let mut totals = [0; 3];
    let mut sources = discover_sources(root).map_err(|e| e.to_string())?;
    sources.sort();
    for s in sources {
        // A nested package has its own configuration and is compared on its own.
        let owner = s
            .ancestors()
            .skip(1)
            .find(|d| d.join(".dart_tool/package_config.json").exists());
        if owner != Some(root) {
            continue;
        }
        let name = s.strip_prefix(root).unwrap_or(&s).display().to_string();
        if o.filter
            .as_ref()
            .is_some_and(|f| !name.contains(f.as_str()))
        {
            continue;
        }
        let outcome = match c.program.load(&uri(&s)) {
            Some(lib) => c.compile(&lib),
            None => Outcome::Nothing(Vec::new()),
        };
        if let (Outcome::Generated { warnings, .. } | Outcome::Nothing(warnings), true) =
            (&outcome, o.warnings)
        {
            warnings.iter().for_each(|w| println!("  {w}"));
        }
        let map = o.maps.then(|| {
            let generated = s.with_extension("ngx.dart");
            let relative = generated.strip_prefix(root).unwrap_or(&generated);
            root.join(".dart_tool/ngx/template_maps")
                .join(format!("{}.map", relative.display()))
        });
        match verdict(outcome, &s, map.as_deref()) {
            None => {}
            Some(Verdict::Identical) => {
                totals[0] += 1;
                if o.all {
                    println!("  identical  {name}");
                }
            }
            Some(Verdict::Different(d)) => {
                totals[1] += 1;
                if !o.summary {
                    println!("  DIFFERENT  {name}: {d}");
                }
            }
            Some(Verdict::Refused(problems)) => {
                totals[2] += 1;
                let mut reasons: Vec<&str> = problems
                    .iter()
                    .map(|p| {
                        p.split_once("unsupported: ")
                            .map_or("error of the official compiler", |(_, f)| f)
                    })
                    .collect();
                reasons.sort_unstable();
                reasons.dedup();
                for r in reasons {
                    *features.entry(r.to_string()).or_default() += 1;
                }
                if !o.summary {
                    println!("  refused    {name}");
                    let shown = if o.all { problems.len() } else { 3 };
                    let problems = problems.iter().take(shown);
                    problems.for_each(|p| println!("      {p}"));
                }
            }
        }
    }
    Ok(totals)
}

/// Generates the whole package once, from a cold cache.
fn generate(root: &Path, o: &Options) -> Result<(Duration, usize), String> {
    let start = Instant::now();
    let c = open(root, o.sass, &o.configurations)?;
    let sources = discover_sources(root).map_err(|e| e.to_string())?;
    let (next, bytes) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        for _ in 0..o.jobs {
            s.spawn(|| {
                while let Some(source) = sources.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let Some(lib) = c.program.load(&uri(source)) else {
                        continue;
                    };
                    if let Outcome::Generated {
                        text, companion, ..
                    } = c.compile(&Arc::clone(&lib))
                    {
                        let len = text.len() + companion.map_or(0, |c| c.len());
                        bytes.fetch_add(len, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    Ok((start.elapsed(), bytes.into_inner()))
}

fn run(o: &Options) -> Result<bool, String> {
    let mut features = BTreeMap::new();
    let mut different = 0;
    for root in &o.roots {
        let root = canonical(root).map_err(|e| format!("{}: {e}", root.display()))?;
        let [identical, d, refused] = compare(&root, o, &mut features)?;
        different += d;
        println!(
            "{}: {identical} identical, {d} different, {refused} refused",
            root.display()
        );
        let mut best: Option<(Duration, usize)> = None;
        for _ in 0..o.runs {
            let run = generate(&root, o)?;
            best = Some(best.map_or(run, |b| b.min(run)));
        }
        if let Some((time, bytes)) = best {
            println!(
                "  provisional time: {:.1} ms for {bytes} bytes ({} thread(s), best of {})",
                time.as_secs_f64() * 1000.0,
                o.jobs,
                o.runs
            );
        }
    }
    if !features.is_empty() {
        println!("Reasons to refuse (libraries):");
        let mut features: Vec<_> = features.into_iter().collect();
        features.sort_by_key(|f| std::cmp::Reverse(f.1));
        features.iter().for_each(|(f, n)| println!("  {n:5}  {f}"));
    }
    Ok(different == 0)
}

fn main() -> ExitCode {
    let Some(o) = options() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match run(&o) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
