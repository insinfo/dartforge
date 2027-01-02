//! The units of the production file in parts (`docs/JS-PRODUCAO-TAMANHO.md`
//! §24): which deferred imports must be loaded before each element runs.
//!
//! The graph is the one the engine recorded while the world grew
//! ([`Engine::edges`]): an edge for every use, from the item being processed to
//! the element used. The initial file is the world without the deferred
//! accesses ([`crate::Computation::split_deferred`]). Each deferred import
//! reaches, from its entries (the elements of its accesses and what those
//! accesses use), what the initial file does not have; an element goes to the set of imports that reach it, as
//! `dart2js`'s output units.
//!
//! The rule: the code of a unit finds everything it uses in the initial file,
//! in its own unit or in one that every import of its set also loads. Three
//! things make it more than a search from the entries:
//!
//! * The initial file may have the code of an element without the world of the
//!   initial file having walked it: a member of an object that it makes and
//!   only a part calls, or a branch that only the arguments of a part take.
//!   What such code uses starts from **every** import, because any of them may
//!   be the first to run it (`dart2js` leaves it in the main file).
//! * The initial file may have a class that only a part makes (it uses a
//!   static member of it). The class stays there, but what its members use is
//!   reached from the parts that make it, as if the class were theirs.
//! * A use that reaches a live element again is an edge, but what comes with
//!   the element (its class, the superclasses, the members of a class) is
//!   marked only once, by the first use. Those links are taken from the
//!   program, not from the edges, and a dispatched member is never reached by
//!   the name that called it: its object has it.
//!
//! A weak reference is an edge too, which counts when something else keeps its
//! target.

use crate::{Cause, ClassLevel, Engine, World, WorldInput, node};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, LibraryId, VariableId,
};
use dartforge_intern::SymbolId;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

/// The unit of every element: 0 is the initial file, `k > 0` the set
/// [`Units::sets`]`[k - 1]` of deferred imports (`library::prefix` keys).
#[derive(Debug, Default, Clone)]
pub struct Units {
    /// The deferred imports, by key, in a stable order.
    pub imports: Vec<String>,
    /// The sets of imports of the units after the initial one (indices into
    /// [`Units::imports`]), in a stable order.
    pub sets: Vec<Vec<u32>>,
    pub of_function: Vec<u32>,
    pub of_variable: Vec<u32>,
    pub of_class: Vec<u32>,
}

impl Units {
    /// No element out of the initial file.
    pub fn is_single(&self) -> bool {
        self.sets.is_empty()
    }
    pub fn function(&self, f: FunctionElementId) -> u32 {
        self.of_function.get(f.0 as usize).copied().unwrap_or(0)
    }
    pub fn variable(&self, v: VariableId) -> u32 {
        self.of_variable.get(v.0 as usize).copied().unwrap_or(0)
    }
    pub fn class(&self, c: ClassId) -> u32 {
        self.of_class.get(c.0 as usize).copied().unwrap_or(0)
    }
    /// Whether the code of the unit `of` always finds the unit `other` loaded:
    /// `other` is the initial file or the same unit, or every import that
    /// loads `of` also loads it.
    pub fn finds(&self, of: u32, other: u32) -> bool {
        let set = |u: u32| self.sets.get((u as usize).wrapping_sub(1));
        other == 0
            || of == other
            || match (set(of), set(other)) {
                (Some(of), Some(other)) => of.iter().all(|k| other.binary_search(k).is_ok()),
                _ => false,
            }
    }
}

/// The class of an [`crate::instance_node`].
pub(crate) fn instance_of(n: u32) -> Option<ClassId> {
    (n >> 30 == 0 && n > 0).then(|| ClassId(n - 1))
}

fn element_node(e: Element) -> Option<u32> {
    match e {
        Element::Function(f) => Some(node(Cause::Function(f))),
        Element::Variable(v) => Some(node(Cause::Variable(v))),
        Element::Class(c) => Some(node(Cause::Class(c))),
        _ => None,
    }
}

/// What [`Graph::units`] reads of the engine: the graph and the levels of the
/// whole world ([`crate::Computation::into_graph`]), without the rest of the
/// engine and its memory.
pub struct Graph<'a> {
    e: WorldInput<'a>,
    edges: Vec<(u32, u32)>,
    classes: Vec<ClassLevel>,
    fn_live: Vec<bool>,
    var_live: Vec<bool>,
    deferred_uses: Vec<(LibraryId, SymbolId, u32)>,
    deferred_seen: Vec<(LibraryId, SymbolId, Element)>,
}

impl<'a> Graph<'a> {
    pub(crate) fn of(m: Engine<'a>) -> Option<Graph<'a>> {
        Some(Graph {
            e: m.e,
            edges: m.edges?,
            classes: m.classes,
            fn_live: m.fn_live,
            var_live: m.var_live,
            deferred_uses: m.deferred_uses,
            deferred_seen: m.deferred_seen,
        })
    }

    /// [`crate::Computation::units`].
    pub fn units(&self, initial: &World) -> Units {
        compute(
            View {
                e: self.e,
                edges: Some(&self.edges),
                classes: &self.classes,
                fn_live: &self.fn_live,
                var_live: &self.var_live,
                deferred_uses: &self.deferred_uses,
                deferred_seen: &self.deferred_seen,
            },
            initial,
        )
    }
}

/// The parts of an engine (or of a [`Graph`]) the units come from.
pub(crate) struct View<'v, 'a> {
    pub e: WorldInput<'a>,
    pub edges: Option<&'v [(u32, u32)]>,
    pub classes: &'v [ClassLevel],
    pub fn_live: &'v [bool],
    pub var_live: &'v [bool],
    pub deferred_uses: &'v [(LibraryId, SymbolId, u32)],
    pub deferred_seen: &'v [(LibraryId, SymbolId, Element)],
}

impl<'v, 'a> View<'v, 'a> {
    pub(crate) fn of(m: &'v Engine<'a>) -> View<'v, 'a> {
        View {
            e: m.e,
            edges: m.edges.as_deref(),
            classes: &m.classes,
            fn_live: &m.fn_live,
            var_live: &m.var_live,
            deferred_uses: &m.deferred_uses,
            deferred_seen: &m.deferred_seen,
        }
    }
}

pub(crate) fn compute(m: View<'_, '_>, initial: &World) -> Units {
    let p = m.e.program;
    let (nf, nv, nc) = (p.functions.len(), p.variables.len(), p.classes.len());
    let mut units = Units {
        of_function: vec![0; nf],
        of_variable: vec![0; nv],
        of_class: vec![0; nc],
        ..Default::default()
    };
    let Some(edges) = m.edges else {
        return units;
    };
    // The classes the initial file needs as objects: those it constructs, and
    // those it only names as types (`ComponentDef<C>`, `is C`) when nothing
    // constructs them anywhere; then any class with a static member or a
    // constructor the initial file runs, and every superclass and mixin of
    // those (their prototypes are built when the initial file loads). A class
    // the initial file only names as a type while a part constructs it goes
    // to the part with its members, as in `dart2js`: a type needs the
    // recipe, not the class.
    let mut keep = vec![false; nc];
    for (c, k) in keep.iter_mut().enumerate() {
        *k = match initial.class_level(ClassId(c as u32)) {
            ClassLevel::Dead => false,
            ClassLevel::Instantiated => true,
            ClassLevel::Type => m.classes.get(c).copied() != Some(ClassLevel::Instantiated),
        };
    }
    for (c, class) in p.classes.iter().enumerate() {
        if keep[c] {
            continue;
        }
        let runs = (class
            .static_members
            .values()
            .chain(class.constructors.values()))
        .any(|&f| initial.is_live_function(f))
            || (class.fields.iter()).any(|&v| p.variable(v).static_ && initial.is_live_variable(v))
            // The members of an extension type are static functions of its object:
            // what runs them does not construct it (`value as Name`, a member
            // inherited from another extension type). An `external` one is a member of
            // the JavaScript object.
            || class.kind == ClassKind::ExtensionType
                && (class.instance_members.values())
                    .any(|&f| initial.is_live_function(f) && !p.function(f).external);
        if runs {
            keep[c] = true;
        }
    }
    let mut stack: Vec<ClassId> = (0..nc)
        .filter(|&c| keep[c])
        .map(|c| ClassId(c as u32))
        .collect();
    while let Some(c) = stack.pop() {
        let class = p.class(c);
        for &s in class.supertype_class.iter().chain(&class.mixin_classes) {
            if !keep[s.0 as usize] {
                keep[s.0 as usize] = true;
                stack.push(s);
            }
        }
    }
    // Whether the world of the initial file walked a node, so that what it uses
    // is there too. The SDK stays in the initial file. A class counts when the
    // initial file makes an object of it: what a class uses is what its members
    // use. (`keep` says where the code of the class is.)
    let in_initial = |n: u32| -> bool {
        let id = n & ((1 << 30) - 1);
        match n >> 30 {
            1 => {
                let f = FunctionElementId(id);
                initial.is_live_function(f) || p.library(p.function(f).library).is_sdk
            }
            2 => {
                let v = VariableId(id);
                initial.is_live_variable(v) || p.library(p.variable(v).library).is_sdk
            }
            3 => {
                let c = ClassId(id);
                initial.class_level(c) == ClassLevel::Instantiated
                    || p.library(p.class(c).library).is_sdk
            }
            _ => true,
        }
    };
    let constructor = |f: FunctionElementId| {
        matches!(
            p.function(f).kind,
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor
        )
    };
    // Found through the object, not by name: it is there when the object is.
    let dispatched = |f: FunctionElementId| {
        let func = p.function(f);
        !func.static_
            && !constructor(f)
            && (func.class).is_some_and(|c| p.class(c).kind != ClassKind::ExtensionType)
    };
    // The adjacency of what may go to a part, and what starts from every import.
    let mut next: HashMap<u32, Vec<u32>> = HashMap::default();
    let mut from_every: Vec<u32> = Vec::new();
    // The element a use needs, when the initial file does not have it, and whether
    // it needs its object: a class that is only a type does not.
    let needed = |to: u32| -> Option<(u32, bool)> {
        // Only weak references lead to a function that the program does not have.
        if to >> 30 == 1 && !m.fn_live[(to & ((1 << 30) - 1)) as usize] {
            return None;
        }
        let made = instance_of(to).map(|c| node(Cause::Class(c)));
        let target = made.unwrap_or(to);
        let found = in_initial(target)
            || (target >> 30 == 1 && dispatched(FunctionElementId(target & ((1 << 30) - 1))));
        (!found).then_some((target, made.is_some() || target >> 30 != 3))
    };
    for &(from, to) in edges {
        let Some((target, object)) = needed(to).filter(|(target, _)| *target != from) else {
            continue;
        };
        if !in_initial(from) {
            next.entry(from).or_default().push(target);
        } else if object {
            // The initial file names many classes only as types.
            match instance_of(to) {
                // It reads the primary constructor (`Engine::use_constructor_function`).
                Some(c) if p.class(c).kind == ClassKind::ExtensionType => keep[c.0 as usize] = true,
                _ => from_every.push(target),
            }
        }
    }
    // What comes with an element: the class of a static member, of a
    // constructor, of a member of an extension type and of a static variable, the
    // superclass and the mixins of a class, and the members of an object.
    for (i, f) in p.functions.iter().enumerate() {
        let Some(c) = f.class else { continue };
        let id = FunctionElementId(i as u32);
        let (class, member) = (node(Cause::Class(c)), node(Cause::Function(id)));
        if !m.fn_live.get(i).copied().unwrap_or(false) || in_initial(member) {
            continue;
        }
        if in_initial(class) {
            if dispatched(id) {
                from_every.push(member);
            }
            continue;
        }
        if dispatched(id) {
            next.entry(class).or_default().push(member);
        } else {
            next.entry(member).or_default().push(class);
        }
    }
    for (i, v) in p.variables.iter().enumerate() {
        let Some(c) = v.class else { continue };
        let (class, member) = (
            node(Cause::Class(c)),
            node(Cause::Variable(VariableId(i as u32))),
        );
        if m.var_live.get(i).copied().unwrap_or(false) && !in_initial(member) && !in_initial(class)
        {
            next.entry(member).or_default().push(class);
        }
    }
    for (i, class) in p.classes.iter().enumerate() {
        let from = node(Cause::Class(ClassId(i as u32)));
        if m.classes.get(i).is_none_or(|l| *l == ClassLevel::Dead) || in_initial(from) {
            continue;
        }
        for &s in class.supertype_class.iter().chain(&class.mixin_classes) {
            let to = node(Cause::Class(s));
            if !in_initial(to) {
                next.entry(from).or_default().push(to);
            }
        }
    }
    // The entries of each import: the elements accessed through its prefix, in the
    // initial file's world and anywhere else, and what those accesses use.
    let mut entries: std::collections::BTreeMap<String, Vec<u32>> = Default::default();
    let import = |library: LibraryId, prefix: SymbolId| {
        let uri = &p.library(library).uri;
        format!("{uri}::{}", m.e.interner.resolve(prefix))
    };
    for &(library, prefix, to) in m.deferred_uses {
        if let Some((target, true)) = needed(to) {
            let key = import(library, prefix);
            entries.entry(key).or_default().push(target);
        }
    }
    for (library, prefix, element) in initial.deferred_entries().iter().chain(m.deferred_seen) {
        let key = import(*library, *prefix);
        if let Some(n) = element_node(*element)
            && !in_initial(n)
        {
            entries.entry(key).or_default().push(n);
        } else {
            entries.entry(key).or_default();
        }
    }
    units.imports = entries.keys().cloned().collect();
    // Everything that `starts` reach and `seen` does not have yet.
    let search = |starts: Vec<u32>, seen: &mut HashSet<u32>| {
        let mut stack = starts;
        while let Some(n) = stack.pop() {
            if !seen.insert(n) {
                continue;
            }
            if let Some(out) = next.get(&n) {
                stack.extend(out.iter().copied().filter(|t| !seen.contains(t)));
            }
        }
    };
    let mut every: HashSet<u32> = HashSet::default();
    search(from_every, &mut every);
    // The imports that reach each node, as a sorted list. What starts from
    // every import leads only to more of it, so no search goes through it.
    let mut reached: HashMap<u32, Vec<u32>> = HashMap::default();
    for (k, starts) in entries.values().enumerate() {
        let mut seen = HashSet::default();
        let mut stack: Vec<u32> = starts.clone();
        while let Some(n) = stack.pop() {
            if every.contains(&n) || !seen.insert(n) {
                continue;
            }
            reached.entry(n).or_default().push(k as u32);
            if let Some(out) = next.get(&n) {
                stack.extend(out.iter().copied().filter(|t| !seen.contains(t)));
            }
        }
    }
    // The code of these stays in the initial file: the classes it has, with
    // their members.
    let stays = |n: u32| {
        let id = n & ((1 << 30) - 1);
        match n >> 30 {
            1 => {
                let f = p.function(FunctionElementId(id));
                !f.static_ && f.class.is_some_and(|c| keep[c.0 as usize])
            }
            3 => keep[id as usize],
            _ => false,
        }
    };
    // Live, without the initial file having it and without a known use (the SDK
    // or the runtime caused it): it runs only after some import, any of them.
    let mut unknown: Vec<u32> = Vec::new();
    let mut note = |n: u32| {
        if !in_initial(n) && !stays(n) && !every.contains(&n) && !reached.contains_key(&n) {
            unknown.push(n);
        }
    };
    for (i, f) in p.functions.iter().enumerate() {
        let id = FunctionElementId(i as u32);
        // The implicit accessors go with their variable, the members with
        // their class.
        if m.fn_live.get(i).copied().unwrap_or(false)
            && f.kind != FunctionKind::ImplicitAccessor
            && !dispatched(id)
        {
            note(node(Cause::Function(id)));
        }
    }
    for (i, live) in m.var_live.iter().enumerate() {
        if *live {
            note(node(Cause::Variable(VariableId(i as u32))));
        }
    }
    for (i, level) in m.classes.iter().enumerate() {
        if *level != ClassLevel::Dead {
            note(node(Cause::Class(ClassId(i as u32))));
        }
    }
    search(unknown, &mut every);
    let all: Vec<u32> = (0..units.imports.len() as u32).collect();
    if !all.is_empty() {
        for &n in &every {
            reached.insert(n, all.clone());
        }
    }
    reached.retain(|&n, _| !stays(n));
    let mut sets: Vec<Vec<u32>> = reached.values().cloned().collect();
    sets.sort();
    sets.dedup();
    let index: HashMap<&Vec<u32>, u32> = sets
        .iter()
        .enumerate()
        .map(|(i, s)| (s, i as u32 + 1))
        .collect();
    for (n, set) in &reached {
        let u = index[set];
        let id = (n & ((1 << 30) - 1)) as usize;
        match n >> 30 {
            1 => units.of_function[id] = u,
            2 => units.of_variable[id] = u,
            3 => units.of_class[id] = u,
            _ => {}
        }
    }
    // Instance members go with their class.
    for (i, f) in p.functions.iter().enumerate() {
        if let Some(c) = f.class
            && !f.static_
        {
            units.of_function[i] = units.of_class[c.0 as usize];
        }
    }
    units.sets = sets;
    units
}
