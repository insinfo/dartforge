//! The closed world (`crates/world`) as seen by the emitter
//! (`emit_js::filter`).

use dartforge_elements::model::{ClassId, FunctionElementId, Program, VariableId};
use dartforge_emit_js::filter::{Callable, Level, Liveness, State};
use dartforge_world::{ClassLevel, World};
use std::sync::atomic::{AtomicU64, Ordering};

/// The short recipe ids of one emission, and the classes whose id it asked for, to
/// write it ([`Liveness::recipe_id`]). Who reads the text back (`verify::Reader`,
/// `own_sdk::recipe_names`) knows an id only as the name of one of them: a text of the
/// program that looks like the id of another class names nothing. Some of them may not
/// be in the text: the emitter drops part of what it writes.
#[derive(Debug)]
pub struct RecipeIds {
    /// Of each class (index: `ClassId`).
    ids: Vec<String>,
    /// One bit for each class, set by the threads of the emission.
    asked: Vec<AtomicU64>,
}

impl RecipeIds {
    fn new(ids: Vec<String>) -> RecipeIds {
        let words = ids.len().div_ceil(64);
        RecipeIds {
            ids,
            asked: (0..words).map(|_| AtomicU64::new(0)).collect(),
        }
    }

    /// The ids in the order of the program (`dartforge_emit_js::recipe_ids`).
    pub fn in_program_order(program: &Program, interner: &dartforge_intern::Interner) -> RecipeIds {
        RecipeIds::new(dartforge_emit_js::recipe_ids(program, interner))
    }

    /// The ids ranked by `world`: the live classes among the
    /// frequent ones first (`int`, `String`, `List`…), then the instantiated
    /// classes, then those only used as types, then the dead ones
    /// (`dartforge_emit_js::recipe_ids_ranked`). The live classes get the short
    /// ids and the name table (`t$N`) has no holes for the dead ones. Ranking by
    /// how often the text cites each class was measured too: a little smaller in
    /// the corpus, but larger in gzip and in both projects.
    /// `DARTFORGE_JSPROD_RANKED_IDS=0` keeps the program's order.
    pub fn ranked(
        world: &World,
        program: &Program,
        interner: &dartforge_intern::Interner,
    ) -> RecipeIds {
        if dartforge_elements::env_switch!("DARTFORGE_JSPROD_RANKED_IDS").is_some_and(|v| v == "0")
        {
            return RecipeIds::in_program_order(program, interner);
        }
        RecipeIds::new(dartforge_emit_js::recipe_ids_ranked(
            program,
            interner,
            |c, frequent| match world.class_level(c) {
                ClassLevel::Dead => (2u8, 0u8),
                ClassLevel::Instantiated => (u8::from(!frequent), 0),
                ClassLevel::Type => (u8::from(!frequent), 1),
            },
        ))
    }

    fn ask(&self, c: ClassId) -> &str {
        let c = c.0 as usize;
        let (word, bit) = (&self.asked[c / 64], 1u64 << (c % 64));
        // Almost every recipe is of a class already noted: only reading leaves the word
        // in the cache of every thread.
        if word.load(Ordering::Relaxed) & bit == 0 {
            word.fetch_or(bit, Ordering::Relaxed);
        }
        &self.ids[c]
    }

    /// The ids asked for and their classes, in the order of the program. Complete once
    /// the threads of the emission have ended.
    pub fn asked(&self) -> impl Iterator<Item = (&str, ClassId)> {
        (self.ids.iter().enumerate())
            .filter(move |(c, _)| (self.asked[c / 64].load(Ordering::Relaxed) >> (c % 64)) & 1 != 0)
            .map(|(c, id)| (id.as_str(), ClassId(c as u32)))
    }
}

/// Which functions check their parameters on entry, where the level checks
/// parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryChecks {
    None,
    /// Those that JavaScript may call (`World::javascript_calls`).
    Exposed,
    /// Every function of the program.
    Every,
}

/// What every thread of one emission reads of its world and options.
pub struct Round<'m> {
    pub world: &'m World,
    pub program: &'m Program,
    pub interner: &'m dartforge_intern::Interner,
    /// Verifier mode: what is dead becomes a *stub* that reports the call
    /// (`dart_podado("…")`) instead of disappearing.
    pub stub: bool,
    /// Names whose signature entries are emitted (those of dynamic dispatch
    /// and of the *tearoffs* in the text); `None`: all of them.
    pub signatures: Option<&'m rustc_hash::FxHashSet<String>>,
    /// Names torn off through their `dartx` symbol (`dart.bind(o, $name)`):
    /// the `dartx` signature entries of Dart classes outside the native
    /// chains; `None`: all of them.
    pub symbol_signatures: Option<&'m rustc_hash::FxHashSet<String>>,
    /// The short recipe ids, which note the classes this emission asks for.
    pub recipe_ids: &'m RecipeIds,
    /// Short keys for named parameters (`named_args.rs`).
    pub named_args: Option<&'m crate::named_args::NamedArgs>,
    /// `--omit-implicit-checks` (`-O3`, `-O4`).
    pub omit_implicit_checks: bool,
    /// [`dartforge_emit_js::filter::Liveness::host_values`].
    pub host_values: bool,
    /// `--trust-primitives` (`-O4`).
    pub trust_primitives: bool,
    /// `--omit-late-names` (`-O2` up).
    pub omit_late_names: bool,
    /// `--legacy-browsers`.
    pub legacy_browsers: bool,
    /// `identityHashCode` of `dart:core` (`None`: unknown, assumed live).
    pub identity_hash: Option<FunctionElementId>,
    /// `equals` of `dart:_runtime` (`None`: unknown, assumed live).
    pub runtime_equals: Option<FunctionElementId>,
    /// The shortened named-parameter keys the text's function types cite
    /// (`own_sdk::named_keys_in_recipes`): the runtime's printer translates
    /// them back (`dart.namedSourceName`). `None`: none, no table.
    pub named_source_keys: Option<&'m std::collections::BTreeSet<String>>,
    /// [`rti_live`] of the round's world.
    pub rti_live: bool,
    /// [`Liveness::unit_markers`]: the program has a deferred import.
    pub unit_markers: bool,
    pub entry_checks: EntryChecks,
}

/// A [`Round`] as the emitter's filter, for one thread.
pub struct Adapter<'m> {
    pub round: &'m Round<'m>,
    /// Constant conditions and `assert` (profile with the own SDK).
    pub constants: Option<&'m dartforge_world::Constants<'m>>,
}

impl<'m> std::ops::Deref for Adapter<'m> {
    type Target = Round<'m>;
    fn deref(&self) -> &Round<'m> {
        self.round
    }
}

/// Whether the rti may run in `world`: a function of `dart:_rti` is live, or
/// one of the runtime functions that read the rti resources of a class
/// (`isDartClass`, `getClassName`). Monotone over the fixed point: whatever
/// the bootstrap emits once it holds (the rules, `findType`) keeps it.
/// `DARTFORGE_JSPROD_RTI_GATE=0` always says yes.
pub fn rti_live(world: &World, program: &Program, interner: &dartforge_intern::Interner) -> bool {
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_RTI_GATE").is_some_and(|v| v == "0") {
        return true;
    }
    let lib = |uri: &str| program.libraries.iter().position(|l| l.uri == uri);
    let (Some(rti), Some(runtime)) = (lib("dart:_rti"), lib("dart:_runtime")) else {
        return true;
    };
    program.functions.iter().enumerate().any(|(i, f)| {
        let l = f.library.0 as usize;
        (l == rti
            || (l == runtime
                && f.class.is_none()
                && matches!(interner.resolve(f.name), "isDartClass" | "getClassName")))
            && world.is_live_function(FunctionElementId(i as u32))
    })
}

impl Adapter<'_> {
    /// An abstract class or a mixin outside the libraries that declare
    /// native classes (whose JavaScript objects may belong to an abstract
    /// class): the world lists it among the instantiated classes when a
    /// concrete class mixes it in (`ListBase` in the typed arrays), but every
    /// object is an instance of a concrete class, listed on its own. An
    /// extension type, listed when its constructor is called, has no object.
    fn without_own_instances(&self, k: ClassId) -> bool {
        let class = self.program.class(k);
        if class.kind == dartforge_elements::model::ClassKind::ExtensionType {
            return true;
        }
        (class.modifiers.is_abstract() || class.kind == dartforge_elements::model::ClassKind::Mixin)
            && !matches!(
                self.program.library(class.library).uri.as_str(),
                "dart:_interceptors"
                    | "dart:_native_typed_data"
                    | "dart:_js_helper"
                    | "dart:html"
                    | "dart:svg"
                    | "dart:web_audio"
                    | "dart:web_gl"
                    | "dart:indexed_db"
            )
    }

    /// `k` is `JSArray` or `JSString` (`dart:_interceptors`), or a native
    /// typed array of numbers (`dart:_native_typed_data`, below
    /// `NativeTypedArrayOfInt` or `NativeTypedArrayOfDouble`): its `[]` reads
    /// the JavaScript element. The SIMD lists (`NativeInt32x4List`…) build an
    /// object per element and are not.
    fn is_indexable_primitive_class(&self, k: ClassId) -> bool {
        let class = self.program.class(k);
        let lib = self.program.library(class.library).uri.as_str();
        let name = self.interner.resolve(class.name);
        match lib {
            "dart:_interceptors" => matches!(name, "JSArray" | "JSString"),
            "dart:_native_typed_data" => {
                self.world.instantiated_subtypes(k).contains(&k)
                    && self.program.classes.iter().enumerate().any(|(i, c)| {
                        self.program.library(c.library).uri == "dart:_native_typed_data"
                            && matches!(
                                self.interner.resolve(c.name),
                                "NativeTypedArrayOfInt" | "NativeTypedArrayOfDouble"
                            )
                            && self.world.is_subclass(k, ClassId(i as u32))
                    })
            }
            _ => false,
        }
    }

    /// Every class instantiated below `c` passes `test` or has no instances
    /// of its own, and at least one passes. Closures, records and JavaScript's
    /// own objects have no class in the world's list, so nothing is proved
    /// about `Object`, `Function` and `Record`.
    fn instances_all(&self, c: ClassId, test: impl Fn(ClassId) -> bool) -> bool {
        let class = self.program.class(c);
        if Some(class.library) == self.program.core
            && matches!(
                self.interner.resolve(class.name),
                "Object" | "Function" | "Record"
            )
        {
            return false;
        }
        let subs = self.world.instantiated_subtypes(c);
        subs.iter().any(|&k| test(k))
            && subs
                .iter()
                .all(|&k| test(k) || self.without_own_instances(k))
    }
}

impl Liveness for Adapter<'_> {
    fn elided_const_initializer(
        &self,
        unit: dartforge_elements::model::UnitId,
        expr: dartforge_frontend::ast::ExprId,
    ) -> bool {
        self.world.elided_const_initializer(unit, expr)
    }

    fn weak_reference(
        &self,
        unit: dartforge_elements::model::UnitId,
        expr: dartforge_frontend::ast::ExprId,
    ) -> Option<(FunctionElementId, bool)> {
        self.world.weak_reference(unit, expr)
    }

    fn class_level(&self, c: ClassId) -> Level {
        match self.world.class_level(c) {
            ClassLevel::Instantiated => Level::Instantiated,
            ClassLevel::Type => Level::Type,
            ClassLevel::Dead if self.stub => Level::Type,
            ClassLevel::Dead => Level::Dead,
        }
    }
    fn function(&self, f: FunctionElementId) -> State {
        if self.world.is_live_function(f) {
            State::Live
        } else if self.stub && self.program.function(f).extension.is_none() {
            State::Stub
        } else if self.stub {
            // Extension member: the emitter has no stub form for the key
            // `L['Ext|m']`; in verifier mode it stays.
            State::Live
        } else {
            State::Dead
        }
    }
    fn variable(&self, v: VariableId) -> State {
        if self.world.is_live_variable(v) {
            State::Live
        } else if self.stub && self.program.variable(v).extension.is_none() {
            State::Stub
        } else if self.stub {
            State::Live
        } else {
            State::Dead
        }
    }
    fn selector(&self, name: &str) -> bool {
        // `noSuchMethod` forwarders: it is enough for the name to be live in
        // some way (unrestricted or restricted to any cone) — emitting too
        // much only costs bytes.
        self.stub || self.world.selector(name) || self.world.has_restriction(name)
    }
    fn write_selector(&self, base_name: &str) -> bool {
        // The write is live through the setter key in `instance_members`,
        // unrestricted or restricted to any cone (as in `selector`, above):
        // `p.modo = v` with `p: Proxy` only registers `modo_=` in the cone of
        // `Proxy`.
        let key = format!("{base_name}_=");
        self.stub || self.world.selector(&key) || self.world.has_restriction(&key)
    }
    fn tearoff_ctor(&self, f: FunctionElementId) -> bool {
        self.stub || self.world.ctor_tearoff(f)
    }
    fn signature(&self, name: &str) -> bool {
        // The text cites the JS name (`dload(o, "_constructor")`,
        // `dsend(o, "_get")`); the emitter asks with the Dart name of fields
        // and accessors.
        self.signatures.is_none_or(|s| {
            s.contains(name) || s.contains(dartforge_emit_js::body::js_member_name(name).as_str())
        })
    }
    fn symbol_signature(&self, name: &str) -> bool {
        // `DARTFORGE_JSPROD_SYMBOL_SIGNATURES=0` emits every `dartx` entry.
        dartforge_elements::env_switch!("DARTFORGE_JSPROD_SYMBOL_SIGNATURES")
            .is_some_and(|v| v == "0")
            || self.symbol_signatures.is_none_or(|s| {
                s.contains(name)
                    || s.contains(dartforge_emit_js::body::js_member_name(name).as_str())
            })
    }
    fn recipe_id(&self, c: ClassId) -> Option<&str> {
        Some(self.recipe_ids.ask(c))
    }
    fn rti_live(&self) -> bool {
        self.stub || self.rti_live
    }
    fn rti_resources(&self, c: ClassId) -> bool {
        // `DARTFORGE_JSPROD_RTI_RESOURCES=0` emits them for every class.
        self.stub
            || self.world.in_instance_prototype_chain(c)
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_RTI_RESOURCES")
                .is_some_and(|v| v == "0")
    }
    fn identity_hash_code(&self) -> bool {
        // `DARTFORGE_JSPROD_PRIMITIVE_HASH=0` always defines it.
        self.stub
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_PRIMITIVE_HASH")
                .is_some_and(|v| v == "0")
            || self
                .identity_hash
                .is_none_or(|f| self.world.is_live_function(f))
    }
    fn runtime_equals(&self) -> bool {
        self.stub
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_PRIMITIVE_EQUALS")
                .is_some_and(|v| v == "0")
            || self
                .runtime_equals
                .is_none_or(|f| self.world.is_live_function(f))
    }
    fn legacy_types(&self) -> bool {
        self.constants.is_none_or(|c| !c.without_legacy())
    }
    fn dead_case(
        &self,
        u: dartforge_elements::model::UnitId,
        p: dartforge_frontend::ast::PatternId,
    ) -> bool {
        self.constants.is_some_and(|c| c.dead_case(u, p))
    }
    fn keep_asserts(&self) -> bool {
        self.constants.is_none_or(|c| !c.without_asserts())
    }
    fn folds_conditions(&self) -> bool {
        true
    }
    fn unit_markers(&self) -> bool {
        self.round.unit_markers
    }
    fn never_instantiated(&self, c: ClassId) -> bool {
        let class = self.program.class(c);
        !self.program.library(class.library).is_sdk
            && self.world.instantiated_subtypes(c).is_empty()
    }
    fn user_futures(&self, future: ClassId) -> bool {
        self.stub
            || self
                .world
                .instantiated_subtypes(future)
                .iter()
                .map(|&k| self.program.class(k))
                .any(|k| {
                    k.kind != dartforge_elements::model::ClassKind::ExtensionType
                        && !self.program.library(k.library).is_sdk
                })
    }
    fn const_bool(
        &self,
        u: dartforge_elements::model::UnitId,
        x: dartforge_frontend::ast::ExprId,
    ) -> Option<bool> {
        self.constants?.bool_of(u, x)
    }
    fn named_key_of(&self, name: &str) -> Option<&str> {
        self.named_args?.map.get(name).map(String::as_str)
    }
    fn omit_implicit_checks(&self) -> bool {
        self.omit_implicit_checks
    }
    fn every_instance(&self, c: ClassId, test: &dyn Fn(ClassId) -> bool) -> bool {
        self.instances_all(c, test)
    }
    fn host_values(&self) -> bool {
        self.host_values
    }
    fn trust_primitives(&self) -> bool {
        self.trust_primitives
    }
    fn omit_late_names(&self) -> bool {
        self.omit_late_names
    }
    fn legacy_browsers(&self) -> bool {
        self.legacy_browsers
    }
    fn indexable_primitive(&self, c: ClassId) -> bool {
        self.instances_all(c, |k| self.is_indexable_primitive_class(k))
    }
    fn typed_array_class(&self, c: ClassId) -> bool {
        self.instances_all(c, |k| {
            self.is_indexable_primitive_class(k)
                && self.program.library(self.program.class(k).library).uri
                    == "dart:_native_typed_data"
        })
    }
    fn checks_arguments(&self, f: Callable) -> bool {
        let is_of_program = || {
            let library = match f {
                Callable::Member(f) => self.program.function(f).library,
                Callable::Closure(unit, _) => self.program.unit(unit).library,
                Callable::TearOff => return true,
            };
            !self.program.library(library).is_sdk
        };
        match self.entry_checks {
            EntryChecks::None => false,
            // The closures of the SDK check nothing: it gives them to who knows their
            // type. A tear-off is one constant for the whole program, whoever reads it.
            EntryChecks::Exposed => match f {
                Callable::Member(f) => self.world.javascript_calls(f),
                Callable::Closure(..) => self.world.has_javascript_callers() && is_of_program(),
                Callable::TearOff => self.world.has_javascript_callers(),
            },
            EntryChecks::Every => is_of_program(),
        }
    }
    fn named_table(&self) -> Option<String> {
        self.named_args.filter(|n| n.table).map(|n| n.json())
    }
    fn named_source_table(&self) -> Option<String> {
        let keys = self.named_source_keys?;
        Some(self.named_args?.reverse_json(keys))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_recipe_ids_asked_for_name_a_class() {
        // In an order that is not that of the program, as the ranked ones.
        let ids = RecipeIds::new((0..130).rev().map(|n| format!("i{n}")).collect());
        assert_eq!(ids.asked().count(), 0);
        for class in [129, 0, 63, 64, 64] {
            assert_eq!(ids.ask(ClassId(class)), format!("i{}", 129 - class));
        }
        let asked: Vec<(&str, u32)> = ids.asked().map(|(id, c)| (id, c.0)).collect();
        assert_eq!(asked, [("i129", 0), ("i66", 63), ("i65", 64), ("i0", 129)]);
    }
}
