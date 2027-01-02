//! The program of the last compilation, kept with its types.
//!
//! Loading a program, linking its elements and resolving its outline cost the
//! same for one edited line as for the whole project. An edit inside bodies
//! changes none of that: the unit is replaced in the kept program
//! ([`dartforge_elements::incremental`]), every element and type keeps its id,
//! and only what is after the outline runs again. An edit of the functions,
//! variables and members of a library declares that library again, with its
//! dependents when its API is another one ([`dartforge_elements::redeclare`]).
//! Any other edit (a directive, a type declaration, a syntax error) refuses the
//! replacement, and the session loads the program again from its cached units.
//!
//! The kept types and elements grow with the edits. When they have grown by
//! half, the next compilation loads again, so the memory of a session has a
//! ceiling that depends on the project, not on the number of edits.

use crate::hashes::{Fnv, library_hashes};
use crate::placements::placements;
use dartforge_analysis::simple_bounds::{self, SimpleBounds};
use dartforge_diagnostics::Diagnostic;
use dartforge_elements::AnalyzedUnitCache;
use dartforge_elements::incremental::swap_unit;
use dartforge_elements::model::{ClassId, LibraryId, Program, UnitId};
use dartforge_elements::redeclare::{NewUnit, redeclare};
use dartforge_intern::Interner;
use dartforge_types::const_eval::citations::Citations;
use dartforge_types::js_annotations;
use dartforge_types::resolved::UnitBodyTypes;
use dartforge_types::{BodyTypes, CoreTypes, OutlineTypes, SharedInference, TypeTable};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The types a table may gain, besides half of what the outline had, before the
/// program is loaded again; the elements too.
const SPARE_TYPES: usize = 4096;

/// An edit that declares again more than one in this many functions of a program
/// with more than [`SPARE_TYPES`] loads it instead.
const REDECLARED: usize = 4;

/// The order of a program's libraries and classes: the ids that the emitted
/// fragments and the order of a module's imports depend on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Numbering {
    /// The URIs of the libraries, in order.
    pub libraries: u64,
    /// The library and the name of each class, in order.
    pub classes: u64,
}

impl Numbering {
    fn of(program: &Program) -> Numbering {
        let (mut libraries, mut classes) = (Fnv::default(), Fnv::default());
        for l in &program.libraries {
            libraries.bytes(l.uri.as_bytes());
            libraries.sep();
        }
        for c in &program.classes {
            classes.num(u64::from(c.library.0) << 32 | u64::from(c.name.as_u32()));
        }
        Numbering {
            libraries: libraries.value(),
            classes: classes.value(),
        }
    }
}

/// A loaded program with its resolved outline.
pub(crate) struct World {
    pub program: Program,
    pub table: TypeTable,
    pub core: CoreTypes,
    pub outline: OutlineTypes,
    /// What resolving the outline reported, with the unit of each.
    pub outline_diagnostics: Vec<(UnitId, Diagnostic)>,
    /// Depends only on the declarations ([`dartforge_emit_js::rejection`]).
    pub bounds: SimpleBounds,
    pub numbering: Numbering,
    /// Where the program puts the classes of each library ([`placements`]).
    pub placements: Vec<u64>,
    /// What emission knows of the declarations.
    pub facts: dartforge_emit_js::ctx::FactsCache,
    /// What the annotations of interop of the program are read from, computed by
    /// [`World::lend_cited`].
    interop: Option<Vec<js_annotations::Source>>,
    /// The bodies of libraries inferred only for the constants that others
    /// cite, by unit ([`World::lend_cited`]).
    cited: HashMap<LibraryId, Vec<(usize, UnitBodyTypes)>>,
    /// What the inferences of the edits since the program was loaded have in
    /// common: the interfaces of the classes, the types of the variables and the
    /// body tables, which belong to the whole program.
    shared: SharedInference,
    /// The user libraries that import or export each library.
    importers: HashMap<LibraryId, Vec<LibraryId>>,
    /// The types and type parameters of the outline, and the functions of the
    /// program, when it was loaded.
    outline_size: (usize, usize, usize),
}

impl World {
    /// Resolves the outline of `program`.
    pub fn new(program: Program, interner: &Interner) -> World {
        let mut table = TypeTable::new();
        table.for_compile = true;
        table.web_target = true;
        let core = CoreTypes::init(&mut table, &program, interner);
        let (outline, diagnostics, units) =
            dartforge_types::resolve_outline_with_units(&program, interner, &mut table, &core);
        let bounds = simple_bounds::compute(&program);
        let mut importers: HashMap<LibraryId, Vec<LibraryId>> = HashMap::new();
        for (i, l) in program.libraries.iter().enumerate() {
            if l.is_sdk {
                continue;
            }
            let targets = (l.imports.iter().map(|x| x.library))
                .chain(l.exports.iter().map(|x| x.library))
                .filter(|t| !program.library(*t).is_sdk);
            for target in targets {
                let of_target = importers.entry(target).or_default();
                // The library's own imports come together: a repeated one is the
                // last entry.
                if of_target.last() != Some(&LibraryId(i as u32)) {
                    of_target.push(LibraryId(i as u32));
                }
            }
        }
        World {
            outline_size: (
                table.len(),
                table.type_param_count(),
                program.functions.len(),
            ),
            numbering: Numbering::of(&program),
            placements: placements(&program, interner, &outline, &table),
            facts: Default::default(),
            interop: None,
            cited: HashMap::new(),
            shared: SharedInference::default(),
            outline_diagnostics: units.into_iter().zip(diagnostics).collect(),
            program,
            table,
            core,
            outline,
            bounds,
            importers,
        }
    }

    /// The libraries that see a change in the API of one of `changed`, directly
    /// or through others.
    pub fn dependents(&self, changed: &[LibraryId]) -> Vec<LibraryId> {
        let mut seen: HashSet<LibraryId> = changed.iter().copied().collect();
        let mut queue: Vec<LibraryId> = changed.to_vec();
        let mut out = Vec::new();
        while let Some(l) = queue.pop() {
            for &d in self.importers.get(&l).into_iter().flatten() {
                if seen.insert(d) {
                    out.push(d);
                    queue.push(d);
                }
            }
        }
        out
    }

    /// The libraries that have a class under one of those of `libraries`.
    pub fn with_subclasses(&self, libraries: &[LibraryId]) -> Vec<LibraryId> {
        let bases: HashSet<LibraryId> = libraries.iter().copied().collect();
        let mut under: HashMap<ClassId, bool> = HashMap::new();
        (self.dependents(libraries).into_iter())
            .filter(|l| {
                (self.program.index().library_classes[l.0 as usize].iter())
                    .any(|&c| self.is_under(c, &bases, &mut under))
            })
            .collect()
    }

    /// Is a supertype of `c`, or `c`, of one of the libraries `bases`?
    fn is_under(
        &self,
        c: ClassId,
        bases: &HashSet<LibraryId>,
        under: &mut HashMap<ClassId, bool>,
    ) -> bool {
        if let Some(&known) = under.get(&c) {
            return known;
        }
        let class = self.program.class(c);
        // A cycle of supertypes ends here.
        under.insert(c, bases.contains(&class.library));
        let found = under[&c]
            || (class.supertype_class.iter())
                .chain(&class.mixin_classes)
                .chain(&class.interface_classes)
                .chain(&class.on_classes)
                .any(|&s| self.is_under(s, bases, under));
        under.insert(c, found);
        found
    }

    /// Have the types or the elements grown enough to start over?
    fn overgrown(&self) -> bool {
        let (types, params, functions) = self.outline_size;
        self.table.len() > types + types / 2 + SPARE_TYPES
            || self.table.type_param_count() > params + params / 2 + SPARE_TYPES
            || self.program.functions.len() > functions + functions / 2 + SPARE_TYPES
    }

    /// Puts the current text of `files` in the program. The units replaced, or
    /// `None` when the program has to be loaded again: the edits are not only of
    /// bodies and members, a file cannot be read or the program grew too much.
    /// Then only the units of this one can still be used, for the load.
    pub fn replace(
        &mut self,
        interner: &mut Interner,
        files: &HashSet<PathBuf>,
        watcher: &mut AnalyzedUnitCache,
    ) -> Option<Vec<UnitId>> {
        if self.overgrown() {
            return None;
        }
        let mut changes: Vec<(UnitId, String)> = Vec::new();
        for (i, u) in self.program.units.iter().enumerate() {
            let Some(path) = u.path.as_ref().filter(|p| files.contains(*p)) else {
                continue;
            };
            if self.program.library(u.library).is_sdk {
                return None;
            }
            watcher.watch(path);
            let text = std::fs::read_to_string(path).ok()?;
            if text == u.source {
                continue;
            }
            let marker = |t: &str| dartforge_frontend::features::version_marker(t).map(|m| m.0);
            if marker(&text) != marker(&u.source) {
                return None;
            }
            changes.push((UnitId(i as u32), text));
        }
        let mut redeclaring: Vec<NewUnit> = Vec::new();
        for (unit, text) in &changes {
            self.without_diagnostics(*unit)?;
            let Ok(swapped) = swap_unit(&mut self.program, interner, *unit, text, false) else {
                redeclaring.push(NewUnit::parse(&self.program, interner, *unit, text).ok()?);
                continue;
            };
            // A syntax error is reported by the load, which also looks at the
            // rest of the program.
            if swapped.has_syntax_errors()
                || !self.outline.remap_written_types(*unit, swapped.type_map())
            {
                return None;
            }
            self.cited.remove(&self.program.unit(*unit).library);
        }
        if !changes.is_empty() {
            // The places of the annotations move with the text, and none appears without
            // a declaration again.
            self.interop = self.interop.take().filter(Vec::is_empty);
        }
        if !redeclaring.is_empty() {
            self.redeclare(interner, redeclaring)?;
        }
        Some(changes.into_iter().map(|(u, _)| u).collect())
    }

    /// A diagnostic of the outline in a changed unit would move with the text, or
    /// be of something that is no longer there.
    fn without_diagnostics(&self, unit: UnitId) -> Option<()> {
        (!self.outline_diagnostics.iter().any(|(u, _)| *u == unit)).then_some(())
    }

    /// Puts `units` in the program and declares their libraries again, with the
    /// ones that depend on those whose API changed.
    fn redeclare(&mut self, interner: &mut Interner, units: Vec<NewUnit>) -> Option<()> {
        let mut edited: Vec<LibraryId> = (units.iter())
            .map(|u| self.program.unit(u.unit()).library)
            .collect();
        edited.sort_unstable();
        edited.dedup();
        let api = |program: &Program| -> Vec<u64> {
            (edited.iter())
                .map(|&l| library_hashes(program, l).api)
                .collect()
        };
        let before = api(&self.program);
        let trees = (units.into_iter())
            .map(|u| (u.unit(), u.install(&mut self.program)))
            .collect();
        let changed: Vec<LibraryId> = (edited.iter().zip(before).zip(api(&self.program)))
            .filter(|((_, before), after)| before != after)
            .map(|((&l, _), _)| l)
            .collect();
        let mut libraries = self.dependents(&changed);
        libraries.extend(&edited);
        libraries.sort_unstable();
        libraries.dedup();
        let index = self.program.index();
        let functions: usize = (libraries.iter())
            .map(|l| index.library_functions[l.0 as usize].len())
            .sum();
        if functions > (self.program.functions.len() / REDECLARED).max(SPARE_TYPES) {
            return None;
        }
        for l in &libraries {
            for &u in &self.program.library(*l).units {
                self.without_diagnostics(u)?;
            }
        }
        let fresh = redeclare(&mut self.program, interner, &libraries).ok()?;
        let (outline, diagnostics) = dartforge_types::resolve_redeclared(
            &self.program,
            interner,
            &mut self.table,
            &self.core,
            std::mem::take(&mut self.outline),
            &libraries,
            &trees,
            fresh,
        );
        self.outline = outline;
        self.outline_diagnostics.extend(diagnostics);
        let seen_by = self.dependents(&libraries);
        (self.shared).redeclared(&self.program, &libraries, &seen_by);
        for l in libraries.iter().chain(&seen_by) {
            self.cited.remove(l);
        }
        self.facts.clear();
        self.interop = None;
        Some(())
    }

    /// Infers the bodies of `libraries`, with the unit of each diagnostic. The
    /// tables go back with [`World::return_bodies`].
    pub fn infer(
        &mut self,
        interner: &Interner,
        libraries: &[LibraryId],
    ) -> (BodyTypes, Vec<Diagnostic>, Vec<Option<UnitId>>) {
        dartforge_types::infer_library_bodies_shared(
            &self.program,
            interner,
            &mut self.table,
            &self.core,
            &mut self.outline,
            libraries,
            true,
            &self.shared,
        )
    }

    /// Lets go of what only makes the next inference faster, after one of much of
    /// the program ([`SharedInference::forget_interfaces`]).
    pub fn shed(&self) {
        self.shared.forget_interfaces();
    }

    /// Takes back the tables of [`World::infer`], after [`World::return_cited`],
    /// for the inference of the next edit.
    pub fn return_bodies(&mut self, bodies: BodyTypes) {
        (self.shared).recycle(&self.program, bodies, self.core.dynamic_);
    }

    /// Gives `bodies` (inferred for `inferred`) the bodies of the libraries whose
    /// constants those cite, and adds them to `inferred`: a constant expression is
    /// judged and emitted by its value, as in a compilation of the whole program. So
    /// are the annotations of interop of all the program, which the emission reads.
    /// What was inferred for an earlier edit is used again; the libraries lent
    /// return with [`World::return_cited`].
    pub fn lend_cited(
        &mut self,
        interner: &Interner,
        bodies: &mut BodyTypes,
        inferred: &mut HashSet<LibraryId>,
    ) -> Vec<LibraryId> {
        let mut lent = Vec::new();
        let of: Vec<LibraryId> = inferred.iter().copied().collect();
        let mut citations = Citations::new(&self.program, interner, bodies, &of);
        let (program, table, outline) = (&self.program, &self.table, &self.outline);
        let mut libraries = (0u32..).zip(&program.libraries);
        if libraries.any(|(i, l)| !l.is_sdk && !inferred.contains(&LibraryId(i))) {
            let sources = (self.interop)
                .get_or_insert_with(|| js_annotations::sources(program, interner, table, outline));
            citations.annotations(program, sources);
        }
        loop {
            let cited = citations.libraries(&self.program);
            if cited.is_empty() {
                return lent;
            }
            let new: Vec<LibraryId> = (cited.into_iter())
                .filter(|l| !inferred.contains(l))
                .collect();
            let missing: Vec<LibraryId> = (new.iter().copied())
                .filter(|l| !self.cited.contains_key(l))
                .collect();
            if !missing.is_empty() {
                // Their diagnostics were reported when they compiled.
                let (mut theirs, _, _) = self.infer(interner, &missing);
                for l in missing {
                    let units = (self.program.library(l).units.iter())
                        .map(|u| u.0 as usize)
                        .map(|i| (i, std::mem::take(&mut theirs.units[i])))
                        .collect();
                    self.cited.insert(l, units);
                }
                (self.shared).recycle(&self.program, theirs, self.core.dynamic_);
            }
            for l in &new {
                for (i, types) in self.cited.get_mut(l).into_iter().flatten() {
                    std::mem::swap(&mut bodies.units[*i], types);
                }
            }
            inferred.extend(new.iter().copied());
            lent.extend(new);
            citations.follow(&self.program, bodies);
        }
    }

    /// Takes back what [`World::lend_cited`] lent.
    pub fn return_cited(&mut self, bodies: &mut BodyTypes, lent: &[LibraryId]) {
        for l in lent {
            for (i, types) in self.cited.get_mut(l).into_iter().flatten() {
                std::mem::swap(&mut bodies.units[*i], types);
            }
        }
    }
}
