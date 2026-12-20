//! What one edit of a resident session costs, in work and not only in time.
//!
//! `cargo run --release -p dartforge-dev --example edits -- <entry.dart>
//! <package_config.json> <out> [--repeat N] [-Dname=value…] [--edit <file> <old> <new>]…`
//!
//! Each edit is made and undone `N` times; the line printed is of the last one:
//! allocations and bytes allocated, the libraries inferred, judged and emitted,
//! the modules and bytes written, and the time of each phase (which only means
//! something on an idle machine; the counts always do). The files are restored
//! at the end. With `--repeat` in the thousands, a sampling profiler attached to
//! the process shows where the time of an edit goes.
#[global_allocator]
static ALLOCATOR: dartforge_instrument::CountingAllocator = dartforge_instrument::CountingAllocator;

use dartforge_dev::{Report, Session};
use dartforge_elements::sdk::LanguageOptions;
use std::path::PathBuf;

struct Edit {
    file: PathBuf,
    original: String,
    edited: String,
    label: String,
}

impl Drop for Edit {
    fn drop(&mut self) {
        std::fs::write(&self.file, &self.original).expect("restore the edited file");
    }
}

fn row(label: &str, r: &Report, allocations: usize, bytes: u64) {
    let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
    println!(
        "{label}\n  {:.1} ms: load {:.1}, outline {:.1}, hashes {:.1}, inference {:.1}, errors {:.1}, emission {:.1} (context {:.1}), write {:.1}\n  \
         {allocations} allocations; {} units read, {} libraries with a new body, {} with a new API, {} dependents, {} modules emitted, {} written, {bytes} bytes",
        ms(r.total()),
        ms(r.load),
        ms(r.outline),
        ms(r.hashes),
        ms(r.bodies),
        ms(r.errors),
        ms(r.emit),
        ms(r.emit_context),
        ms(r.write),
        r.reanalyzed_units,
        r.body_changed.len(),
        r.api_changed.len(),
        r.invalidated_dependents,
        r.reemitted_modules,
        r.written_modules,
    );
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut positional = Vec::new();
    let mut language = LanguageOptions::default();
    let mut edits = Vec::new();
    let mut repeat = 5;
    while let Some(a) = args.next() {
        if a == "--repeat" {
            repeat = args
                .next()
                .and_then(|n| n.parse().ok())
                .expect("--repeat N");
        } else if a == "--edit" {
            let mut next = || args.next().expect("--edit <file> <old> <new>");
            let file = PathBuf::from(next());
            let (old, new) = (next(), next());
            let original = std::fs::read_to_string(&file).expect("a file to edit");
            assert!(original.contains(&old), "{old:?} is not in {file:?}");
            let edited = original.replacen(&old, &new, 1);
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            edits.push(Edit {
                label: format!("{name}: {old:?} -> {new:?}"),
                original,
                edited,
                file,
            });
        } else if let Some(d) = a.strip_prefix("-D") {
            language.defines.push(d.to_string());
        } else {
            positional.push(PathBuf::from(a));
        }
    }
    let [entry, packages, output] = &positional[..] else {
        panic!("usage: edits <entry.dart> <package_config.json> <out> …");
    };
    let mut session =
        Session::with_language(entry, None, Some(packages), output, &language).expect("a session");
    let mut compile = |label: Option<&str>, changed: Option<&Edit>| {
        if let Some(e) = changed {
            session.file_changed(&e.file);
        }
        let before = dartforge_instrument::allocation_count();
        let report = session.compile().unwrap_or_else(|e| panic!("{e}"));
        let allocations = dartforge_instrument::allocation_count() - before;
        if let Some(label) = label {
            let bytes = (report.changed_modules.iter())
                .filter_map(|m| std::fs::metadata(output.join(m)).ok())
                .map(|m| m.len())
                .sum();
            row(label, &report, allocations, bytes);
        }
    };
    compile(Some("first"), None);
    for e in &edits {
        for i in 0..repeat {
            std::fs::write(&e.file, &e.edited).expect("edit");
            compile((i + 1 == repeat).then_some(&e.label), Some(e));
            std::fs::write(&e.file, &e.original).expect("undo");
            compile(None, Some(e));
        }
    }
    println!(
        "live: {:.1} MiB",
        dartforge_instrument::live_bytes() as f64 / 1_048_576.0
    );
}
