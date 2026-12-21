//! The units of the production file in parts (`docs/JS-PRODUCAO-TAMANHO.md`
//! §24): which deferred imports must be loaded before each element runs.
//!
//! The graph is the one the engine recorded while the world grew
//! ([`Engine::edges`]): an edge for every use, from the item being processed to
//! the element used. The initial file is the world without the deferred
//! accesses ([`crate::Computation::split_deferred`]). Each deferred import
//! reaches, from its entries (the elements of its accesses), what the initial
//! file does not have; an element goes to the set of imports that reach it, as
//! `dart2js`'s output units.

use crate::{Cause, ClassLevel, Engine, World, WorldInput, node};
use dartforge_elements::model::{ClassId, Element, FunctionElementId, LibraryId, VariableId};
use dartforge_intern::SymbolId;
use rustc_hash::FxHashMap as HashMap;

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
    deferred_seen: Vec<(LibraryId, SymbolId, Element)>,
}

impl<'a> Graph<'a> {
    pub(crate) fn of(m: Engine<'a>) -> Option<Graph<'a>> {
        Some(Graph {
            e: m.e,
            edges: m.edges?,
            classes: m.classes,
            fn_live: m.fn_live,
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
    pub deferred_seen: &'v [(LibraryId, SymbolId, Element)],
}

impl<'v, 'a> View<'v, 'a> {
    pub(crate) fn of(m: &'v Engine<'a>) -> View<'v, 'a> {
        View {
            e: m.e,
            edges: m.edges.as_deref(),
            classes: &m.classes,
            fn_live: &m.fn_live,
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
            || (class.fields.iter()).any(|&v| p.variable(v).static_ && initial.is_live_variable(v));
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
    // A node the initial file has, or that is not of the program (the SDK stays
    // in the initial file), is never in a part.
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
                keep[c.0 as usize] || p.library(p.class(c).library).is_sdk
            }
            _ => true,
        }
    };
    // The adjacency of what may go to a part, and the members a class carries.
    let mut next: HashMap<u32, Vec<u32>> = HashMap::default();
    for &(from, to) in edges {
        if !in_initial(from) && !in_initial(to) && from != to {
            next.entry(from).or_default().push(to);
        }
    }
    for (i, f) in p.functions.iter().enumerate() {
        if let Some(c) = f.class
            && !f.static_
            && m.fn_live.get(i).copied().unwrap_or(false)
        {
            let (from, to) = (
                node(Cause::Class(c)),
                node(Cause::Function(FunctionElementId(i as u32))),
            );
            if !in_initial(from) && !in_initial(to) {
                next.entry(from).or_default().push(to);
            }
        }
    }
    // The entries of each import: the accesses of the initial file's world
    // and those met anywhere else.
    let mut entries: std::collections::BTreeMap<String, Vec<u32>> = Default::default();
    for (library, prefix, element) in initial.deferred_entries().iter().chain(m.deferred_seen) {
        let key = format!(
            "{}::{}",
            p.library(*library).uri,
            m.e.interner.resolve(*prefix)
        );
        if let Some(n) = element_node(*element)
            && !in_initial(n)
        {
            entries.entry(key).or_default().push(n);
        } else {
            entries.entry(key).or_default();
        }
    }
    units.imports = entries.keys().cloned().collect();
    // The imports that reach each node, as a sorted list.
    let mut reached: HashMap<u32, Vec<u32>> = HashMap::default();
    for (k, starts) in entries.values().enumerate() {
        let mut stack: Vec<u32> = starts.clone();
        let mut seen: rustc_hash::FxHashSet<u32> = Default::default();
        while let Some(n) = stack.pop() {
            if !seen.insert(n) {
                continue;
            }
            reached.entry(n).or_default().push(k as u32);
            if let Some(out) = next.get(&n) {
                stack.extend(out.iter().copied().filter(|t| !seen.contains(t)));
            }
        }
    }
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
