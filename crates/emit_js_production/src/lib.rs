//! **Production** profile of the JavaScript backend: one file, with only what
//! the closed world reaches. The whole plan, with the reference studied and
//! the measurements that motivate it, is in `docs/JS-PRODUCAO.md`.
//!
//! Two prunings, one for each kind of code (`docs/JS-PRODUCAO.md` §1.2):
//!
//! * **user and package code** is pruned **before** emission, by the closed
//!   world computed over the element model (`crates/world`); the development
//!   emitter (`crates/emit_js`) receives the world as a filter and does not
//!   emit what is dead. Without a filter it is byte for byte the usual one;
//! * **`dart_sdk.js`**, which comes already compiled by DDC, is pruned on the
//!   text (`sdk.rs`), with the roots read from the already-pruned user text.
//!
//! The emitted text is checked against the world (`verify.rs`): whatever the
//! text cites and the world pruned comes back as a root, and the world is
//! recomputed.

pub mod alias_this;
pub mod bundle;
pub mod cache;
mod constant_sites;
pub mod filter;
pub mod flatten;
pub mod inline;
pub mod mangle;
pub mod minify;
pub mod named_args;
pub mod own_sdk;
pub mod parts;
pub mod polyfills;
pub mod private_names;
pub mod properties;
pub mod reach;
pub mod regexp;
pub mod rti_rules;
pub mod scan;
pub mod sdk;
pub mod shapes;
pub mod timing;
pub mod unwrap;
pub mod verify;

use std::time::{Duration, Instant};

/// What the production compilation produced, with the numbers the report
/// cares about (and that `crates/differential` prints).
pub struct Production {
    /// The single file; with parts, the initial file
    /// ([`parts::FILE_NAME_PLACEHOLDER`] still in it: [`Production::name_parts`]).
    pub js: String,
    /// The part files of the deferred imports (`parts.rs`): unit and text of
    /// `<file>_N.part.js`. Empty without deferred imports.
    pub parts: Vec<(u32, String)>,
    /// Development-profile modules that went in.
    pub modules: usize,
    /// `import` cycles found (should be empty; see `bundle::order`).
    pub cycles: Vec<String>,
    /// Size of `dart_sdk.js` before and after pruning.
    pub sdk_before: usize,
    pub sdk_after: usize,
    /// Units of `dart_sdk.js`: total and live.
    pub sdk_units: usize,
    pub sdk_live: usize,
    /// Bytes of the user and package modules that went into the file.
    pub user: usize,
    /// File size before compaction (equal to `js.len()` without it).
    pub before_compaction: usize,
    /// The user's closed world, when computed.
    pub world: Option<WorldReport>,
    /// Where the `dart_sdk.js` index came from (`cache.rs`) and how much it
    /// cost to obtain; `None` when assembly built it on its own.
    pub index: Option<(cache::Origin, Duration)>,
    /// Fixed point and re-emission of `dart_sdk.js` over the index.
    pub prune_time: Duration,
    /// Wall time of each phase (own SDK only), without overlap but for `"fixed
    /// point"`, whose parts are in [`WorldReport`].
    pub phases: Vec<timing::Phase>,
    /// Wall time of the whole compilation (own SDK only).
    pub total: Duration,
}

/// Numbers of the user's closed world (`docs/PESQUISA-OTIMIZACAO.md` §10:
/// a report, not just a number).
#[derive(Debug, Clone, Default)]
pub struct WorldReport {
    pub stats: dartforge_world::Statistics,
    /// World computation (all rounds).
    pub world_time: Duration,
    /// Filtered emission (all rounds).
    pub emit_time: Duration,
    /// Text verifier (all rounds) — the cost of the always-on verifier.
    pub verify_time: Duration,
    /// World→emission→verification rounds until the fixed point (1 = nothing
    /// was missing).
    pub rounds: usize,
    /// Of those, the rounds that emitted every module (own SDK only: the
    /// others emit the SDK and what changed).
    pub whole_rounds: usize,
    /// The analysis did not converge and the file went out without pruning
    /// the user code (the full emission).
    pub pruning_disabled: bool,
    /// What the verifier found missing (gaps in the analysis).
    pub fixes: Vec<String>,
    /// Pending references with no matching element (should be empty).
    pub no_element: Vec<String>,
    /// Inconsistencies of the dry-run check (`DARTFORGE_JSPROD_CHECK=1`).
    pub inconsistencies: Option<usize>,
    /// Words of the live `JS()` *templates* in the final world (JS names).
    pub js_names: rustc_hash::FxHashSet<String>,
    /// The named-parameter map used in the final emission (`named_args.rs`).
    pub named_args: Option<crate::named_args::NamedArgs>,
    /// The short recipe ids of the final emission; `None`: it had no filter, and
    /// the ids have the order of the program.
    pub recipe_ids: Option<std::sync::Arc<filter::RecipeIds>>,
    /// The property and recipe names of the final world, when the fixed point
    /// computed them alongside the units of the parts.
    pub precomputed: Option<Precomputed>,
}

/// [`WorldReport::precomputed`]: [`properties::compute`] and
/// [`own_sdk::recipe_names`] of the final world, and their time.
#[derive(Clone)]
pub struct Precomputed {
    pub names: properties::Names,
    pub rti: rustc_hash::FxHashMap<String, String>,
    pub time: Duration,
}

impl std::fmt::Debug for Precomputed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Precomputed")
            .field("time", &self.time)
            .finish_non_exhaustive()
    }
}

/// Profile options.
#[derive(Clone, Copy)]
pub struct Options {
    /// Prune `dart_sdk.js` by reachability (step 2 of the plan).
    pub prune_sdk: bool,
    /// Split the classes of `dart_sdk.js` per member (step 4 of the plan).
    pub per_member: bool,
    /// Prune user code by the closed world (step 5 of the plan).
    pub prune_user: bool,
    /// Verifier mode: what the world says is dead is emitted as a *stub*
    /// that reports the call (`DARTFORGE-PODADO: …` on stderr, exit 97).
    pub stub: bool,
    /// Compact the file (comments and whitespace that does not separate
    /// tokens; `minify.rs`), step 7 of the plan.
    pub minify: bool,
    /// Compile the SDK through our own pipeline (the emitter's SDK mode,
    /// `docs/JS-PRODUCAO-SDK-PROPRIO.md`) instead of pruning DDC's
    /// `dart_sdk.js`. `--sdk-ddc` goes back to the old path.
    pub own_sdk: bool,
    /// `--enable-asserts`: the program's `assert`s are emitted. Off by
    /// default, as in `dart2js` (`docs/JS-PRODUCAO-TAMANHO.md` §3.3).
    pub asserts: bool,
    /// The optimization level (`-O1`…`-O4`) the flags below were derived
    /// from ([`Options::with_level`]).
    pub level: OptimizationLevel,
    /// `--omit-implicit-checks` (`-O3`, `-O4`): no implicit downcasts, no
    /// boolean conditions and no parameter checks (covariance, dynamic-call
    /// arguments), as `dart2js`. Unsafe.
    pub omit_implicit_checks: bool,
    /// `--trust-primitives` (`-O4`): no index range checks on the indexable
    /// primitives, as `dart2js`. Unsafe.
    pub trust_primitives: bool,
    /// `--omit-late-names` (`-O2` up): the `LateError` messages leave the
    /// variable's name out, as `dart2js`.
    pub omit_late_names: bool,
    /// `--legacy-browsers`: no syntax newer than ES2017 in the file, and
    /// `globalThis` defined where the browser lacks it
    /// (`docs/JS-PRODUCAO.md`, "Navegadores antigos"). Off by default; only
    /// the own SDK has it.
    pub legacy_browsers: bool,
}

/// The `dart2js` optimization levels (`dart compile js -O1`…`-O4`, 3.6.2
/// `options.dart`, `deriveOptions`), with the same meanings
/// (`docs/JS-PRODUCAO-TAMANHO.md` §21):
///
/// * `-O1`: the closed world and every optimization that keeps the
///   semantics, without minification;
/// * `-O2` (the default here; `dart2js`'s is `-O1`): `-O1` plus
///   minification and the `LateError` messages without names;
/// * `-O3`: `-O2` plus `--omit-implicit-checks`;
/// * `-O4`: `-O3` plus `--trust-primitives`.
///
/// ```
/// use dartforge_emit_js_production::OptimizationLevel;
/// assert_eq!(OptimizationLevel::parse("-O4"), Ok(OptimizationLevel::O4));
/// assert!(OptimizationLevel::O3 > OptimizationLevel::O2);
/// assert!(OptimizationLevel::parse("-O0").is_err());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OptimizationLevel {
    O1 = 1,
    O2 = 2,
    O3 = 3,
    O4 = 4,
}

impl OptimizationLevel {
    /// `-O1`…`-O4`.
    ///
    /// # Errors
    ///
    /// Any other text, `-O0` included (`dart2js`'s debugging level, without
    /// inlining or inference, has no counterpart here).
    pub fn parse(option: &str) -> Result<OptimizationLevel, String> {
        match option {
            "-O1" => Ok(OptimizationLevel::O1),
            "-O2" => Ok(OptimizationLevel::O2),
            "-O3" => Ok(OptimizationLevel::O3),
            "-O4" => Ok(OptimizationLevel::O4),
            _ => Err(format!(
                "unsupported optimization level '{option}', supported levels are: 1, 2, 3, 4"
            )),
        }
    }

    /// The level's number.
    pub fn number(self) -> u8 {
        self as u8
    }
}

impl Options {
    /// `self` with the flags of `level`, as `dart2js` derives them.
    ///
    /// ```
    /// use dartforge_emit_js_production::{OptimizationLevel, Options};
    /// let o1 = Options::default().with_level(OptimizationLevel::O1);
    /// assert!(!o1.minify && !o1.omit_late_names && !o1.omit_implicit_checks);
    /// let o4 = Options::default().with_level(OptimizationLevel::O4);
    /// assert!(o4.minify && o4.omit_implicit_checks && o4.trust_primitives);
    /// ```
    pub fn with_level(self, level: OptimizationLevel) -> Options {
        Options {
            level,
            minify: level >= OptimizationLevel::O2,
            omit_late_names: level >= OptimizationLevel::O2,
            omit_implicit_checks: level >= OptimizationLevel::O3,
            trust_primitives: level >= OptimizationLevel::O4,
            ..self
        }
    }
}

impl Default for Options {
    fn default() -> Self {
        let stub = std::env::var("DARTFORGE_JSPROD_VERIFY").is_ok_and(|v| v == "stub");
        // The own SDK is the default (it passes the whole corpus/js the same
        // as the VM); `DARTFORGE_JSPROD_SDK=ddc` or `--sdk-ddc` go back to the
        // pruned `dart_sdk.js`. The verifier's *stub* mode only exists on the
        // old path.
        let own_sdk = !stub && !std::env::var("DARTFORGE_JSPROD_SDK").is_ok_and(|v| v == "ddc");
        Options {
            prune_sdk: true,
            per_member: true,
            prune_user: true,
            stub,
            minify: true,
            own_sdk,
            asserts: false,
            level: OptimizationLevel::O2,
            omit_implicit_checks: false,
            trust_primitives: false,
            omit_late_names: true,
            legacy_browsers: false,
        }
    }
}

impl Production {
    /// Puts `file` (the name of the main file, `main.dart.js`) in the initial
    /// file's loader: the parts are `<file>_N.part.js` next to it.
    pub fn name_parts(&mut self, file: &str) {
        if !self.parts.is_empty() {
            self.js = self.js.replace(parts::FILE_NAME_PLACEHOLDER, file);
        }
    }
}

/// `language` with the names `dart2js` declares for `fromEnvironment` and
/// `hasEnvironment` (3.6.2 `options.dart`, `deriveOptions`), after those of the
/// user, which they replace. `package:expect` reads in them which checks the
/// level removes, and a program may choose its code by them. dart2js declares
/// one name more since 3.9: false at every level that this profile has. The
/// platform-private libraries are open to the libraries of `dart2js`.
fn with_compiler_declarations(
    language: &dartforge_elements::sdk::LanguageOptions,
    sdk_lib: Option<&std::path::Path>,
    op: Options,
) -> dartforge_elements::sdk::LanguageOptions {
    let mut language = language.clone();
    language.private_library_access = Some(dartforge_elements::PrivateLibraryAccess::Dart2js);
    language.defines.extend([
        format!("dart.web.assertions_enabled={}", op.asserts),
        "dart.tool.dart2js=true".into(),
        format!("dart.tool.dart2js.minify={}", op.minify),
        format!("dart.tool.dart2js.primitives:trust={}", op.trust_primitives),
        format!("dart.tool.dart2js.types:trust={}", op.omit_implicit_checks),
    ]);
    let lib = sdk_lib
        .map(std::path::Path::to_path_buf)
        .or_else(dartforge_elements::sdk::SdkLayout::discover);
    let version = lib.and_then(|lib| dartforge_elements::sdk_discovery::sdk_version(&lib));
    let mut numbers = version
        .iter()
        .flat_map(|v| v.split('.'))
        .map_while(|n| n.parse().ok());
    if (numbers.next(), numbers.next()) >= (Some(3u32), Some(9u32)) {
        let name = "dart.tool.dart2js.disable_rti_optimization";
        language.defines.push(format!("{name}=false"));
    }
    language
}

/// Compiles `input` in the production profile with the SDK compiled through
/// our own pipeline (`docs/JS-PRODUCAO-SDK-PROPRIO.md`): not a single byte of
/// `dart_sdk.js`. It has a stack of its own, whatever the caller's.
///
/// # Errors
///
/// Those of loading, analyzing and emitting the program or the SDK.
pub fn compile_own_sdk(
    input: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    op: Options,
    language: &dartforge_elements::sdk::LanguageOptions,
) -> Result<Production, String> {
    dartforge_elements::parallel::on_deep_stack(|| {
        compile_own_sdk_here(input, sdk_lib, packages, op, language)
    })
}

fn compile_own_sdk_here(
    input: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    op: Options,
    language: &dartforge_elements::sdk::LanguageOptions,
) -> Result<Production, String> {
    let start = Instant::now();
    timing::take();
    let ((e, report, names, rti), load) = dartforge_emit_js::compile_with_options(
        input,
        sdk_lib,
        packages,
        &with_compiler_declarations(language, sdk_lib, op),
        None,
        dartforge_emit_js::SdkBodies::Inferred {
            legacy_browsers: op.legacy_browsers,
        },
        |a| {
            timing::add("end of the analysis", Duration::ZERO);
            timing::give_back();
            let t = Instant::now();
            let (e, mut report) = own_sdk::emit(a, op)?;
            let parts = report.as_ref().map_or(Duration::ZERO, |r| {
                r.world_time
                    + r.emit_time
                    + r.verify_time
                    + r.precomputed.as_ref().map_or(Duration::ZERO, |p| p.time)
            });
            timing::add("fixed point: rest", t.elapsed().saturating_sub(parts));
            if let Some(p) = report.as_mut().and_then(|r| r.precomputed.take()) {
                return Ok((e, report, p.names, p.rti));
            }
            let t = Instant::now();
            let empty = rustc_hash::FxHashSet::default();
            let names = properties::compute(
                a,
                report.as_ref().map_or(&empty, |r| &r.js_names),
                report
                    .as_ref()
                    .and_then(|r| r.named_args.as_ref())
                    .map(|n| &n.map),
            );
            let rti =
                own_sdk::recipe_names(a, report.as_ref().and_then(|r| r.recipe_ids.as_deref()));
            timing::add("property and recipe names", t.elapsed());
            Ok((e, report, names, rti))
        },
    )?;
    timing::give_back();
    let mut p = own_sdk::assemble(e, op, Some(&names), Some(&rti));
    // The emission (with the fixed point in it) comes timed in its parts.
    p.phases = (load.phases.into_iter())
        .filter(|(n, _)| *n != "emission")
        .map(|(name, time)| timing::Phase {
            name,
            time,
            memory: 0,
            peak: 0,
        })
        .chain(timing::take())
        .collect();
    p.total = start.elapsed();
    p.world = report;
    Ok(p)
}

/// Compiles `input` in the production profile.
///
/// `dart_sdk_js` is the DDC runtime (`runtime/ddc/dart_sdk.js`); it is read,
/// pruned and **embedded** in the result. It has a stack of its own, whatever
/// the caller's.
///
/// # Errors
///
/// Failure to read `dart_sdk_js`, and those of loading, analyzing and
/// emitting the program.
pub fn compile(
    input: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    dart_sdk_js: &std::path::Path,
    op: Options,
    language: &dartforge_elements::sdk::LanguageOptions,
) -> Result<Production, String> {
    dartforge_elements::parallel::on_deep_stack(|| {
        compile_here(input, sdk_lib, packages, dart_sdk_js, op, language)
    })
}

fn compile_here(
    input: &std::path::Path,
    sdk_lib: Option<&std::path::Path>,
    packages: Option<&std::path::Path>,
    dart_sdk_js: &std::path::Path,
    op: Options,
    language: &dartforge_elements::sdk::LanguageOptions,
) -> Result<Production, String> {
    let sdk_text = std::fs::read_to_string(dart_sdk_js)
        .map_err(|e| format!("{}: {e}", dart_sdk_js.display()))?;
    let sdk_text = dartforge_emit_js::patch_what_the_code_needs(&sdk_text);
    // The runtime index depends only on the text and on the granularity: it
    // comes from the on-disk cache when there is a valid one (`cache.rs`).
    let t = Instant::now();
    let (index, origin) = cache::load(&sdk_text, op.per_member);
    let index_time = t.elapsed();
    let language = with_compiler_declarations(language, sdk_lib, op);
    let ((emitted, report), _) =
        dartforge_emit_js::compile_with(input, sdk_lib, packages, &language, |a| {
            emit_with_world(a, &index, op)
        })?;
    let mut p = assemble_with_index(&emitted, &sdk_text, op, &index);
    p.world = report;
    p.index = Some((origin, index_time));
    Ok(p)
}

/// Roots of the user's world as seen from JS: `main` and the names that
/// `dart_sdk.js` calls by string (`sdk::dynamic_selectors`, stored in the
/// index).
fn roots(a: &dartforge_emit_js::Analysis<'_>, index: &sdk::SdkIndex) -> dartforge_world::Roots {
    use dartforge_elements::model::Element;
    let mut r = dartforge_world::Roots::default();
    if let (Some(lib), Some(sym)) = (a.program.entry, a.interner.lookup("main"))
        && let Some(Element::Function(f)) = a
            .program
            .library(lib)
            .exported
            .get(&sym)
            .and_then(|b| b.getter)
    {
        r.functions.push(f);
    }
    r.selectors = index.dynamic_selectors();
    r
}

/// Closed world → filtered emission → text verification, until the fixed
/// point.
///
/// # Errors
///
/// Those of the emission.
pub fn emit_with_world(
    a: &dartforge_emit_js::Analysis<'_>,
    index: &sdk::SdkIndex,
    op: Options,
) -> Result<(dartforge_emit_js::Emitted, Option<WorldReport>), String> {
    require_main(a)?;
    validate_weak_references(a)?;
    if !op.prune_user {
        return Ok((a.emit(None)?, None));
    }
    let input = dartforge_world::WorldInput {
        program: a.program,
        interner: a.interner,
        table: a.table,
        outline: a.outline,
        bodies: a.bodies,
    };
    let mut report = WorldReport::default();
    let t = Instant::now();
    let mut roots = roots(a, index);
    report.world_time += t.elapsed();
    // `DARTFORGE_JSPROD_ROUNDS=1` shows the gaps in the analysis without
    // fixing them.
    let max_rounds: usize = std::env::var("DARTFORGE_JSPROD_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8)
        .max(1);
    let slots = dartforge_emit_js::static_slots::StaticSlots::new(a.program, a.interner);
    for round in 1..=max_rounds {
        let t = Instant::now();
        let world = dartforge_world::compute(input, &roots);
        report.world_time += t.elapsed();
        let recipe_ids = filter::RecipeIds::in_program_order(a.program, a.interner);
        let shared = filter::Round {
            world: &world,
            program: a.program,
            interner: a.interner,
            stub: op.stub,
            signatures: None,
            symbol_signatures: None,
            recipe_ids: &recipe_ids,
            named_args: None,
            omit_implicit_checks: false,
            host_values: true,
            trust_primitives: false,
            omit_late_names: op.omit_late_names,
            legacy_browsers: false,
            identity_hash: None,
            runtime_equals: None,
            named_source_keys: None,
            rti_live: true,
            unit_markers: false,
            entry_checks: filter::EntryChecks::None,
        };
        let ad = filter::Adapter {
            round: &shared,
            constants: None,
        };
        let t = Instant::now();
        let emitted = a.emit(Some(&ad))?;
        report.emit_time += t.elapsed();
        let t = Instant::now();
        // JS identifier → library, to translate `L$x.Name` into an element.
        let libs = verify::libraries_from_text(&emitted.modules, a.program);
        let missing = verify::check(
            &emitted.modules,
            &libs,
            a.program,
            a.interner,
            &slots,
            &world,
            &recipe_ids,
        );
        report.verify_time += t.elapsed();
        report.rounds = round;
        report.no_element = missing.no_element.clone();
        if missing.is_empty() || round == max_rounds {
            let mut emitted = emitted;
            if !missing.is_empty() {
                report.fixes.extend(missing.description.iter().cloned());
                report
                    .fixes
                    .push(format!("fixed point not reached in {max_rounds} round(s)"));
                // Without the fixed point, the pruning was not validated: the
                // file goes out with the whole user code (the safe superset),
                // never with the pruned version that still references what it
                // removed.
                let t = Instant::now();
                emitted = a.emit(None)?;
                report.emit_time += t.elapsed();
                report.pruning_disabled = true;
                report
                    .fixes
                    .push("user code pruning disabled: the analysis did not converge".to_string());
            }
            report.stats = world.stats.clone();
            if std::env::var("DARTFORGE_JSPROD_CHECK").is_ok_and(|v| v != "0") {
                let inc = dartforge_world::check_consistency(input, &roots, &world);
                for i in inc.iter().take(10) {
                    eprintln!("[jsprod] world inconsistency: {i:?}");
                }
                report.inconsistencies = Some(inc.len());
            }
            if let Ok(target) = std::env::var("DARTFORGE_JSPROD_WHY") {
                explain(a, &world, &target);
            }
            return Ok((emitted, Some(report)));
        }
        report.fixes.extend(missing.description.iter().cloned());
        roots.functions.extend(missing.functions);
        roots.variables.extend(missing.variables);
        roots.type_classes.extend(missing.classes);
        roots
            .instantiated_classes
            .extend(missing.instantiated_classes);
        roots.tearoffs.extend(missing.tearoffs);
        roots.selectors.extend(missing.selectors);
    }
    unreachable!()
}

/// `DARTFORGE_JSPROD_WHY=Name`: why the class (or function) `Name` is in the
/// file — the chain of causes up to the root.
fn explain(a: &dartforge_emit_js::Analysis<'_>, world: &dartforge_world::World, target: &str) {
    use dartforge_elements::model::{ClassId, FunctionElementId};
    use dartforge_world::Cause;
    let p = a.program;
    let fn_name = |f: FunctionElementId| {
        let func = p.function(f);
        let c = func
            .class
            .map(|c| format!("{}.", a.interner.resolve(p.class(c).name)))
            .unwrap_or_default();
        format!(
            "{}::{c}{}",
            p.library(func.library).uri,
            a.interner.resolve(func.name)
        )
    };
    let mut start: Vec<Cause> = Vec::new();
    for (i, c) in p.classes.iter().enumerate() {
        if a.interner.resolve(c.name) == target && !p.library(c.library).is_sdk {
            start.push(Cause::Class(ClassId(i as u32)));
        }
    }
    for (i, f) in p.functions.iter().enumerate() {
        if a.interner.resolve(f.name) == target
            && !p.library(f.library).is_sdk
            && world.is_live_function(FunctionElementId(i as u32))
        {
            start.push(Cause::Function(FunctionElementId(i as u32)));
        }
    }
    for c in start {
        let mut chain: Vec<String> = Vec::new();
        let mut cur = Some(c);
        while let Some(x) = cur {
            if chain.len() > 40 {
                break;
            }
            let (txt, next) = match x {
                Cause::Root => ("(root)".to_string(), None),
                Cause::Function(f) => (fn_name(f), world.function_cause(f)),
                Cause::Class(k) => (
                    format!(
                        "class {} [{:?}]",
                        a.interner.resolve(p.class(k).name),
                        world.class_level(k)
                    ),
                    world.class_cause(k),
                ),
                Cause::Variable(v) => (
                    format!("variable {}", a.interner.resolve(p.variable(v).name)),
                    world.variable_cause(v),
                ),
            };
            chain.push(txt);
            cur = next;
        }
        eprintln!("[jsprod] {}", chain.join(" <- "));
    }
}

/// Like [`compile`], starting from a development emission already done.
/// Kept separate so that the test needs neither disk nor SDK; the runtime
/// index is built here, without the cache.
pub fn assemble(emitted: &dartforge_emit_js::Emitted, sdk_text: &str, op: Options) -> Production {
    assemble_with_index(emitted, sdk_text, op, &sdk::index(sdk_text, op.per_member))
}

/// Like [`assemble`], with the index of `sdk_text` already obtained (from
/// the cache).
pub fn assemble_with_index(
    emitted: &dartforge_emit_js::Emitted,
    sdk_text: &str,
    op: Options,
    index: &sdk::SdkIndex,
) -> Production {
    let modules: Vec<bundle::Module> = emitted
        .modules
        .iter()
        // The development profile's `preambulo.js` exists only to give
        // `self` to `dart_sdk.js` on Node; in the bundle that is the first
        // line.
        .filter(|(p, _)| p != "preambulo.js")
        .map(|(p, t)| bundle::split(p, t))
        .collect();
    let (modules, cycles) = bundle::order(modules);
    let entry = bundle::entry_from_mjs(&emitted.entry, &modules)
        .unwrap_or_else(|| "L$main.main()".to_string());

    let sdk_before = sdk_text.len();
    let t = Instant::now();
    let (sdk_pruned, units, live) = if op.prune_sdk {
        let roots = sdk::user_roots(&modules, bundle::entry_arguments(&emitted.entry));
        sdk::prune_with_index(sdk_text, index, &roots)
    } else {
        (bundle::sdk_without_export(sdk_text), 0, 0)
    };
    let prune_time = t.elapsed();
    let sdk_after = sdk_pruned.len();
    let user = modules
        .iter()
        .map(|m| m.body.len() + m.namespaces.iter().map(|n| n.len() + 1).sum::<usize>())
        .sum();

    let preamble = if op.stub { bundle::STUB_PREAMBLE } else { "" };
    let js = bundle::assemble(&sdk_pruned, &modules, &entry, preamble);
    debug_assert!(
        // Determinism is a requirement (`docs/PESQUISA-OTIMIZACAO.md` §11):
        // `dartforge serve` reloads per generation, and a generation that
        // changes for no reason is a defect the user sees. In debug builds,
        // this checks for free that the file does not depend on the internal
        // order of anything.
        bundle::assemble(&sdk_pruned, &modules, &entry, preamble) == js,
        "assembly is not deterministic"
    );
    let before_compaction = js.len();
    let js = if op.minify { minify::compact(&js) } else { js };
    Production {
        js,
        parts: Vec::new(),
        modules: modules.len(),
        cycles,
        sdk_before,
        sdk_after,
        sdk_units: units,
        sdk_live: live,
        user,
        before_compaction,
        world: None,
        index: None,
        prune_time,
        phases: Vec::new(),
        total: Duration::ZERO,
    }
}

/// Refuses a program whose entry library neither declares nor exports `main`,
/// as `dart2js` does: the file would only fail when it runs.
fn require_main(a: &dartforge_emit_js::Analysis<'_>) -> Result<(), String> {
    match dartforge_emit_js::module::entry_main_library(a.program, a.interner) {
        Some(_) => Ok(()),
        None => Err(
            "compile error: the program does not define a `main` function \
             (Invoked Dart programs must have a 'main' function defined)"
                .to_string(),
        ),
    }
}

/// Validate the constant weak-reference contract before any liveness pruning.
fn validate_weak_references(a: &dartforge_emit_js::Analysis<'_>) -> Result<(), String> {
    let mut table = a.table.clone();
    let inferred = a
        .program
        .libraries
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.is_sdk)
        .map(|(i, _)| dartforge_elements::model::LibraryId(i as u32))
        .collect();
    let weak = dartforge_types::static_weak_references::normalize(
        a.program, a.interner, &mut table, a.core, a.outline, a.bodies, &inferred,
    );
    if weak.issues.is_empty() {
        return Ok(());
    }
    Err(weak
        .issues
        .iter()
        .map(|(unit, offset, code)| {
            format!(
                "{}:{offset}: invalid static weak reference: {code}",
                a.program.unit(*unit).uri
            )
        })
        .collect::<Vec<_>>()
        .join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emitted() -> dartforge_emit_js::Emitted {
        dartforge_emit_js::Emitted {
            modules: vec![
                (
                    "main.js".into(),
                    concat!(
                        "var L$main = Object.create(dart.library);\n",
                        "export { L$main as main };\n",
                        "import { core, dart } from './dart_sdk.js';\n",
                        "import { util as L$util } from './util.js';\n",
                        "L$main.main = function main() { core.print(L$util.dobro(21)); };\n",
                    )
                    .into(),
                ),
                (
                    "util.js".into(),
                    concat!(
                        "var L$util = Object.create(dart.library);\n",
                        "export { L$util as util };\n",
                        "import { dart } from './dart_sdk.js';\n",
                        "L$util.dobro = function dobro(x) { return x * 2; };\n",
                    )
                    .into(),
                ),
                (
                    "preambulo.js".into(),
                    "if (typeof self === 'undefined') globalThis.self = globalThis;\n".into(),
                ),
            ],
            entry: "import { main as m } from './main.js';\nm.main();\n".into(),
            paths: Default::default(),
        }
    }

    const SDK: &str = concat!(
        "var core = Object.create(dart.library);\n",
        "export { dart, core };\n",
        "core.print = function print(o) { console.log(o); };\n",
        "core.Morta = class Morta {};\n",
    );

    #[test]
    fn assembles_one_file_in_topological_order() {
        let p = assemble(
            &emitted(),
            SDK,
            Options {
                prune_sdk: false,
                per_member: false,
                prune_user: false,
                stub: false,
                minify: false,
                own_sdk: false,
                asserts: true,
                ..Options::default()
            },
        );
        assert!(p.cycles.is_empty());
        assert_eq!(p.modules, 2);
        // `util.js` imports nothing, so it comes before `main.js`.
        let a = p.js.find("L$util.dobro").unwrap();
        let b = p.js.find("L$main.main").unwrap();
        assert!(a < b, "a dependency must come before whoever imports it");
        // No `import`/`export` in the final file.
        assert!(!p.js.contains("\nimport "), "an import was left over");
        assert!(!p.js.contains("\nexport "), "an export was left over");
        // The namespaces are hoisted; the bodies stay in IIFEs.
        assert!(p.js.contains("var L$util = Object.create(dart.library);\n"));
        assert!(p.js.contains("(function () {"));
        assert!(p.js.trim_end().ends_with("L$main.main();"));
    }

    /// The libraries stay **separate** after bundling: this is the rule at
    /// the top of `docs/JS-PRODUCAO.md` (share representation, yes; unify
    /// library identity, no).
    #[test]
    fn bundling_does_not_merge_libraries() {
        let p = assemble(
            &emitted(),
            SDK,
            Options {
                prune_sdk: false,
                per_member: false,
                prune_user: false,
                stub: false,
                minify: false,
                own_sdk: false,
                asserts: true,
                ..Options::default()
            },
        );
        assert_eq!(
            p.js.matches("Object.create(dart.library)").count(),
            3,
            "core + the user's two"
        );
    }

    /// Determinism (`docs/PESQUISA-OTIMIZACAO.md` §11): two assemblies of the
    /// same inputs give the same file, byte for byte.
    #[test]
    fn assembly_is_deterministic() {
        let op = Options::default();
        let a = assemble(&emitted(), SDK, op);
        let b = assemble(&emitted(), SDK, op);
        assert_eq!(a.js, b.js);
        assert_eq!(a.sdk_after, b.sdk_after);
    }

    /// Pruning removes from the runtime what the program does not reach, and
    /// keeps what it reaches — in the single file, not in a `dart_sdk.js`
    /// next to it.
    #[test]
    fn prunes_the_embedded_runtime() {
        let with = assemble(
            &emitted(),
            SDK,
            Options {
                prune_sdk: true,
                per_member: false,
                prune_user: false,
                stub: false,
                minify: false,
                own_sdk: false,
                asserts: true,
                ..Options::default()
            },
        );
        let without = assemble(
            &emitted(),
            SDK,
            Options {
                prune_sdk: false,
                per_member: false,
                prune_user: false,
                stub: false,
                minify: false,
                own_sdk: false,
                asserts: true,
                ..Options::default()
            },
        );
        assert!(
            with.js.contains("core.print = function"),
            "what the program uses stays"
        );
        assert!(!with.js.contains("core.Morta"), "what it does not use goes");
        assert!(with.sdk_after < without.sdk_after);
    }
}
