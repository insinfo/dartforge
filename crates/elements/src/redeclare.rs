//! Members and top-level functions and variables of a library declared again in
//! a loaded program, without loading it.
//!
//! [`crate::incremental::swap_unit`] accepts an edit inside bodies. This is the
//! next class of edit: a method, a field or a top-level function or variable
//! that appears, disappears or changes its signature, while the directives and
//! the type declarations (classes, mixins, enums, extensions, extension types
//! and typedefs, with their headers) stay as they were. The classes, extensions
//! and typedefs then keep their ids, their supertypes and everything that was
//! computed from them; the functions and the variables of the library are
//! created again after those of the program, by the same code that a load uses,
//! so that their relative order is the one of a load.
//!
//! The steps, for whoever keeps a program:
//!
//! 1. [`NewUnit::parse`] judges the new text against the program;
//! 2. [`NewUnit::install`] puts it in the program;
//! 3. [`redeclare`] declares the libraries again: those with a new text, and the
//!    ones whose outline depends on what the edit declared.
//!
//! Between 2 and 3, or after a [`Refusal`] of 3, the elements of the program do
//! not correspond to its trees: only its units can still be used.
//!
//! The elements replaced stay in the arenas, with nothing that leads to them or
//! from them ([`crate::model::ElementIndex`] does not list them).

use crate::incremental::{Refusal, TypeMap, header_signature, header_types};
use crate::model::{
    ClassId, Element, ExtensionId, FunctionElementId, FunctionKind, FunctionRef, Library,
    LibraryId, Namespace, Program, TypedefId, UnitId, UnitRole, VariableId, VariableRef,
};
use crate::outline;
use dartforge_diagnostics::Span;
use dartforge_frontend::ast::{Ast, CompilationUnit};
use dartforge_intern::{Interner, SymbolId};
use std::collections::HashSet;

/// The new text of a unit whose type declarations are those of the program.
pub struct NewUnit {
    unit: UnitId,
    source: String,
    ast: Ast,
    tree: CompilationUnit,
    skipped: Vec<Span>,
    reference: dartforge_diagnostics::AnalyzerReference,
    types: TypeMap,
}

impl NewUnit {
    /// Parses `text` as the new version of `unit`.
    ///
    /// # Errors
    ///
    /// When the program has to be loaded again: the text has a syntax error, or
    /// the directives or a type declaration changed.
    pub fn parse(
        program: &Program,
        interner: &mut Interner,
        unit: UnitId,
        text: &str,
    ) -> Result<NewUnit, Refusal> {
        let old = program.unit(unit);
        let new = dartforge_frontend::parser::parse_with(text, interner, old.features);
        if !new.diagnostics.is_empty() {
            return Err(Refusal::ShapeChanged("syntax errors"));
        }
        if new.ast.decls.iter().any(|d| d.augment) {
            return Err(Refusal::ShapeChanged("augmentations"));
        }
        let (directives, headers) = header_signature(&old.source, &old.ast, &old.unit)?;
        let (new_directives, new_headers) = header_signature(text, &new.ast, &new.unit)?;
        if directives != new_directives {
            return Err(Refusal::Directives);
        }
        if headers != new_headers {
            return Err(Refusal::Signature);
        }
        let (from, to) = (header_types(&old.ast), header_types(&new.ast));
        if from.len() != to.len() {
            return Err(Refusal::ShapeChanged("header types"));
        }
        Ok(NewUnit {
            unit,
            source: text.to_string(),
            types: from.into_iter().zip(to).collect(),
            ast: new.ast,
            tree: new.unit,
            skipped: new.skipped,
            reference: new.reference,
        })
    }

    /// The unit it replaces.
    pub fn unit(&self) -> UnitId {
        self.unit
    }

    /// Puts the text in the program. Returns the correspondence between the old
    /// and the new type annotations of the type declarations' headers.
    pub fn install(self, program: &mut Program) -> TypeMap {
        let u = &mut program.units[self.unit.0 as usize];
        u.source = self.source;
        u.ast = self.ast;
        u.unit = self.tree;
        u.skipped = self.skipped;
        u.reference = self.reference;
        self.types
    }
}

/// The elements created by [`redeclare`]: those of each arena from here on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fresh {
    pub functions: usize,
    pub variables: usize,
}

/// The public elements of `library`, and the names it declares.
fn declared_names(library: &Library, interner: &Interner) -> (Namespace, HashSet<SymbolId>) {
    let public = (library.declared.iter())
        .filter(|(s, _)| !outline::is_private(**s, interner))
        .map(|(s, b)| (*s, *b))
        .collect();
    (public, library.declared.keys().copied().collect())
}

/// Does `name` lead to a type or to a prefix in the scopes of `library`?
fn names_a_type(library: &Library, name: SymbolId) -> bool {
    let a_type = |scope: &Namespace| {
        scope.get(&name).is_some_and(|b| {
            b.ambiguous
                || matches!(
                    b.getter,
                    Some(Element::Class(_) | Element::Typedef(_) | Element::Prefix(..))
                )
        })
    };
    let any = |scope: &Namespace, prefixes: &std::collections::HashMap<SymbolId, Namespace>| {
        a_type(scope) || prefixes.contains_key(&name) || prefixes.values().any(a_type)
    };
    any(&library.scope, &library.prefixes)
        || (library.unit_scopes.values()).any(|u| any(&u.scope, &u.prefixes))
}

/// The elements of the type declarations of a library, in creation order.
#[derive(Default)]
struct Types {
    classes: Vec<ClassId>,
    extensions: Vec<ExtensionId>,
    typedefs: Vec<TypedefId>,
}

/// Declares `libraries` (in the order of the program) again from their trees.
///
/// Gives back where the new elements start. The scopes of the other libraries
/// that see a declaration of these follow.
///
/// # Errors
///
/// When the program has to be loaded again: one of the libraries has patches,
/// augmentations or a repeated name, or a name that came or went is the one of a
/// type somewhere that sees it.
pub fn redeclare(
    program: &mut Program,
    interner: &mut Interner,
    libraries: &[LibraryId],
) -> Result<Fresh, Refusal> {
    let refused = Err(Refusal::ShapeChanged("library"));
    for &l in libraries {
        let library = program.library(l);
        let patched = |u: &UnitId| program.unit(*u).role == UnitRole::Patch;
        if library.is_sdk
            || library.units.iter().any(patched)
            || !library.representative.is_empty()
            || !library.group_owner.is_empty()
            || program.library_has_augmentations(l)
        {
            return refused;
        }
    }
    let fresh = Fresh {
        functions: program.functions.len(),
        variables: program.variables.len(),
    };
    let old: Vec<Types> = {
        let index = program.index();
        (libraries.iter())
            .map(|&l| {
                let units = &program.library(l).units;
                let mut extensions: Vec<ExtensionId> = (units.iter())
                    .flat_map(|u| index.unit_extensions[u.0 as usize].values().copied())
                    .collect();
                let mut typedefs: Vec<TypedefId> = (units.iter())
                    .flat_map(|u| index.unit_typedefs[u.0 as usize].values().copied())
                    .collect();
                extensions.sort_unstable();
                typedefs.sort_unstable();
                Types {
                    classes: index.library_classes[l.0 as usize].clone(),
                    extensions,
                    typedefs,
                }
            })
            .collect()
    };
    retire(program, libraries);

    let empty = interner.intern("");
    // The libraries whose public elements are others, and the names that came or
    // went, with where.
    let mut public_changed: Vec<LibraryId> = Vec::new();
    let mut moved: Vec<(LibraryId, Vec<SymbolId>)> = Vec::new();
    for (&l, types) in libraries.iter().zip(&old) {
        let (public, names) = declared_names(program.library(l), interner);
        program.libraries[l.0 as usize].declared.clear();
        let from = [
            program.classes.len(),
            program.extensions.len(),
            program.typedefs.len(),
            program.functions.len(),
            program.variables.len(),
        ];
        let mut diagnostics = Vec::new();
        outline::declare_library(program, interner, &mut diagnostics, l, empty);
        let library = program.library(l);
        if !diagnostics.is_empty()
            || !library.representative.is_empty()
            || !fold_types(program, l, types, from)
        {
            return refused;
        }
        let (now_public, now_names) = declared_names(program.library(l), interner);
        if public != now_public {
            public_changed.push(l);
        }
        let moving: Vec<SymbolId> = names.symmetric_difference(&now_names).copied().collect();
        if !moving.is_empty() {
            moved.push((l, moving));
        }
    }
    index(program, libraries);

    let (exporters, mut importers) = seers(program, &public_changed);
    importers.extend(libraries.iter().copied());
    // A name that hides a type, or stops hiding it, changes what a header means.
    let hides = |program: &Program| {
        moved.iter().any(|(l, names)| {
            (exporters.iter().chain(&importers).chain([l]))
                .any(|s| (names.iter()).any(|n| names_a_type(program.library(*s), *n)))
        })
    };
    if hides(program) {
        return refused;
    }
    outline::rebuild_scopes(program, interner, &exporters, &importers);
    if hides(program) {
        return refused;
    }
    Ok(fresh)
}

/// Detaches the functions and variables of `libraries` from the program.
fn retire(program: &mut Program, libraries: &[LibraryId]) {
    let index = program.index();
    let functions: Vec<FunctionElementId> = (libraries.iter())
        .flat_map(|l| index.library_functions[l.0 as usize].iter().copied())
        .collect();
    let variables: Vec<VariableId> = (libraries.iter())
        .flat_map(|l| index.library_variables[l.0 as usize].iter().copied())
        .collect();
    for f in functions {
        let f = &mut program.functions[f.0 as usize];
        f.kind = FunctionKind::ImplicitAccessor;
        f.node = FunctionRef::None;
        (f.class, f.extension, f.variable) = (None, None, None);
        (f.patched_by, f.public_declaration) = (None, None);
    }
    for v in variables {
        let v = &mut program.variables[v.0 as usize];
        v.node = VariableRef::None;
        (v.class, v.extension, v.getter, v.setter) = (None, None, None, None);
    }
}

/// Moves the type declarations just created for `l` (those after `from`) to the
/// elements they had, `old`. `false` when they do not correspond.
fn fold_types(program: &mut Program, l: LibraryId, old: &Types, from: [usize; 5]) -> bool {
    let [classes, extensions, typedefs, functions, variables] = from;
    if program.classes.len() - classes != old.classes.len()
        || program.extensions.len() - extensions != old.extensions.len()
        || program.typedefs.len() - typedefs != old.typedefs.len()
    {
        return false;
    }
    let created = program.classes.split_off(classes);
    for (mut new, &id) in created.into_iter().zip(&old.classes) {
        let kept = &mut program.classes[id.0 as usize];
        let unit = |c: &crate::model::ClassElement| c.decl.map(|d| d.unit);
        if kept.name != new.name || kept.kind != new.kind || unit(kept) != unit(&new) {
            return false;
        }
        new.supertype_class = kept.supertype_class;
        new.mixin_classes = std::mem::take(&mut kept.mixin_classes);
        new.interface_classes = std::mem::take(&mut kept.interface_classes);
        new.on_classes = std::mem::take(&mut kept.on_classes);
        *kept = new;
    }
    let created = program.extensions.split_off(extensions);
    for (new, &id) in created.into_iter().zip(&old.extensions) {
        let kept = &mut program.extensions[id.0 as usize];
        if kept.name != new.name || kept.decl.unit != new.decl.unit {
            return false;
        }
        *kept = new;
    }
    let created = program.typedefs.split_off(typedefs);
    for (new, &id) in created.into_iter().zip(&old.typedefs) {
        let kept = &mut program.typedefs[id.0 as usize];
        if kept.name != new.name || kept.decl.unit != new.decl.unit {
            return false;
        }
        *kept = new;
    }
    let class = |c: &mut Option<ClassId>| {
        if let Some(c) = c {
            *c = old.classes[c.0 as usize - classes];
        }
    };
    let extension = |e: &mut Option<ExtensionId>| {
        if let Some(e) = e {
            *e = old.extensions[e.0 as usize - extensions];
        }
    };
    for f in &mut program.functions[functions..] {
        class(&mut f.class);
        extension(&mut f.extension);
    }
    for v in &mut program.variables[variables..] {
        class(&mut v.class);
        extension(&mut v.extension);
    }
    for b in program.libraries[l.0 as usize].declared.values_mut() {
        for e in [&mut b.getter, &mut b.setter].into_iter().flatten() {
            match e {
                Element::Class(c) => *c = old.classes[c.0 as usize - classes],
                Element::Extension(x) => *x = old.extensions[x.0 as usize - extensions],
                Element::Typedef(t) => *t = old.typedefs[t.0 as usize - typedefs],
                _ => {}
            }
        }
    }
    true
}

/// Brings the program's index up to date with the elements of `libraries`.
fn index(program: &mut Program, libraries: &[LibraryId]) {
    let Some(mut index) = program.element_index.take() else {
        return;
    };
    for &l in libraries {
        index.library_functions[l.0 as usize].clear();
        index.library_variables[l.0 as usize].clear();
        for u in &program.library(l).units {
            let u = u.0 as usize;
            index.unit_functions[u].clear();
            index.unit_variables[u].clear();
            index.unit_classes[u] = (index.library_classes[l.0 as usize].iter())
                .filter_map(|&c| Some((program.class(c).decl?, c)))
                .filter(|(d, _)| d.unit.0 as usize == u)
                .map(|(d, c)| (d.decl, c))
                .collect();
            index.unit_extensions[u] = (index.unit_extensions[u].values())
                .map(|&e| (program.extension(e).decl.decl, e))
                .collect();
            index.unit_typedefs[u] = (index.unit_typedefs[u].values())
                .map(|&t| (program.typedef(t).decl.decl, t))
                .collect();
        }
    }
    index.extend(program);
    let _ = program.element_index.set(index);
}

/// The libraries whose exported namespace has something of `changed` (these
/// first), and those that import one of them.
fn seers(program: &Program, changed: &[LibraryId]) -> (Vec<LibraryId>, Vec<LibraryId>) {
    let user = || {
        (0..program.libraries.len() as u32)
            .map(LibraryId)
            .filter(|l| !program.library(*l).is_sdk)
    };
    let mut exporters: Vec<LibraryId> = changed.to_vec();
    let mut seen: HashSet<LibraryId> = changed.iter().copied().collect();
    loop {
        let more: Vec<LibraryId> = user()
            .filter(|l| !seen.contains(l))
            .filter(|l| (program.library(*l).exports.iter()).any(|e| seen.contains(&e.library)))
            .collect();
        if more.is_empty() {
            break;
        }
        seen.extend(more.iter().copied());
        exporters.extend(more);
    }
    let importers = if seen.is_empty() {
        Vec::new()
    } else {
        user()
            .filter(|l| (program.library(*l).imports.iter()).any(|i| seen.contains(&i.library)))
            .collect()
    };
    (exporters, importers)
}
