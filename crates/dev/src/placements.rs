//! Where a program puts the classes of a library: the classes that mix them in
//! and those that implement them, in any library.
//!
//! The JS of a library depends on more than its text and what it imports. A
//! class that some class mixes in brings the function that initializes the
//! fields of an application; a private field that a mixin application overrides,
//! or that overrides one, is an accessor pair, as the covariant fields of a class
//! implemented outside its prototype chain are, and the field that a class
//! inherits while its interface has the name from another class too. The
//! declaration that decides it (`class C extends A with M {}`) may be in a
//! library that the one of `A` and `M` does not import.
//!
//! The hierarchy only changes when the program is loaded again, so the cost is
//! of a load, not of an edit.

use crate::hashes::Fnv;
use dartforge_elements::model::{ClassId, ClassKind, Program};
use dartforge_types::dump::display_string;
use dartforge_types::{OutlineTypes, Type, TypeTable};
use std::collections::HashSet;

/// A mixin that applies mixins brings them; more levels than these are a cycle.
const NESTED_MIXINS: usize = 32;

struct Hierarchy<'a> {
    program: &'a Program,
    outline: &'a OutlineTypes,
    table: &'a TypeTable,
}

impl Hierarchy<'_> {
    fn is_sdk(&self, c: ClassId) -> bool {
        self.program.library(self.program.class(c).library).is_sdk
    }

    fn classes<'b>(
        &'b self,
        types: &'b [dartforge_types::TypeId],
    ) -> impl Iterator<Item = ClassId> + 'b {
        types.iter().filter_map(|&t| match self.table.get(t) {
            Type::Interface { class, .. } => Some(*class),
            _ => None,
        })
    }

    fn superclass(&self, c: ClassId) -> Option<ClassId> {
        let written = self.outline.classes[c.0 as usize].supertype;
        self.classes(written.as_slice())
            .next()
            .or(self.program.class(c).supertype_class)
    }

    /// The mixins that `c` applies, the nearest to the object first, each one
    /// before those that it applies itself.
    fn applied(&self, c: ClassId, depth: usize, out: &mut Vec<ClassId>) {
        let mixins: Vec<ClassId> = self
            .classes(&self.outline.classes[c.0 as usize].mixins)
            .collect();
        for &m in mixins.iter().rev() {
            out.push(m);
            if depth < NESTED_MIXINS {
                self.applied(m, depth + 1, out);
            }
        }
    }

    /// The classes that the prototype chain of `c` goes through, without `c`,
    /// and how many of them are mixins that `c` applies.
    fn chain(&self, c: ClassId) -> (Vec<ClassId>, usize) {
        let mut chain = Vec::new();
        self.applied(c, 0, &mut chain);
        let own = chain.len();
        let mut seen = HashSet::from([c]);
        let mut above = self.superclass(c);
        while let Some(k) = above {
            if !seen.insert(k) {
                break;
            }
            chain.push(k);
            self.applied(k, 0, &mut chain);
            above = self.superclass(k);
        }
        (chain, own)
    }

    /// Every supertype of `c`, once.
    fn supertypes(&self, c: ClassId) -> Vec<ClassId> {
        let mut out: Vec<ClassId> = Vec::new();
        let mut seen = HashSet::from([c]);
        let mut next = Some(c);
        let mut done = 0;
        while let Some(k) = next {
            let types = &self.outline.classes[k.0 as usize];
            let direct = (self.superclass(k).into_iter())
                .chain(self.classes(&types.mixins))
                .chain(self.classes(&types.interfaces))
                .chain(self.classes(&types.on));
            for s in direct {
                if seen.insert(s) {
                    out.push(s);
                }
            }
            next = out.get(done).copied();
            done += 1;
        }
        out
    }
}

/// The hash, for each library, of where the program puts its classes: empty for
/// one whose classes are only extended. In the order of the libraries.
pub(crate) fn placements(
    program: &Program,
    interner: &dartforge_intern::Interner,
    outline: &OutlineTypes,
    table: &TypeTable,
) -> Vec<u64> {
    let h = Hierarchy {
        program,
        outline,
        table,
    };
    let has_private_field = |c: ClassId| {
        program.class(c).fields.iter().any(|&v| {
            let field = program.variable(v);
            !field.static_ && interner.resolve(field.name).starts_with('_')
        })
    };
    let has_private_member = |c: ClassId| {
        (program.class(c).instance_members.keys())
            .any(|&name| interner.resolve(name).starts_with('_'))
    };
    let mix = |f: &mut Fnv, c: ClassId| {
        let class = program.class(c);
        f.bytes(program.library(class.library).uri.as_bytes());
        f.sep();
        f.bytes(interner.resolve(class.name).as_bytes());
        f.sep();
    };
    let mut out = vec![0u64; program.libraries.len()];
    // Each fact counts once: what matters is that some class of the program
    // does it.
    let mut known = HashSet::new();
    let mut add = |c: ClassId, fact: Fnv| {
        let library = program.class(c).library.0;
        if known.insert((library, fact.value())) {
            let total = &mut out[library as usize];
            *total = total.wrapping_add(fact.value());
        }
    };
    for d in (0..program.classes.len() as u32).map(ClassId) {
        let class = program.class(d);
        // A class of the SDK has no supertype outside it.
        if h.is_sdk(d) || class.kind == ClassKind::ExtensionType {
            continue;
        }
        let (chain, own) = h.chain(d);
        let supertypes = h.supertypes(d);
        for (i, &m) in chain[..own].iter().enumerate() {
            if h.is_sdk(m) {
                continue;
            }
            let mut fact = Fnv::default();
            fact.bytes(b"with");
            mix(&mut fact, m);
            // What the private members of the application override, and what
            // its private fields override in the supertypes of the class.
            if has_private_member(m) {
                for &k in &chain[i + 1..] {
                    mix(&mut fact, k);
                }
                fact.sep();
                for &k in &supertypes {
                    if program.class(k).library == program.class(m).library {
                        mix(&mut fact, k);
                    }
                }
            }
            add(m, fact);
        }
        // A private field that the class inherits, beside an interface with
        // private members of the same library: with another type it asks for a
        // check, or for a member that throws (`unfit_private_members`).
        for &a in &chain {
            if h.is_sdk(a) || !has_private_field(a) {
                continue;
            }
            for &k in &supertypes {
                let same_library = program.class(k).library == program.class(a).library;
                if !same_library || chain.contains(&k) || !has_private_member(k) {
                    continue;
                }
                let mut fact = Fnv::default();
                fact.bytes(b"beside");
                fact.bool(class.modifiers.abstract_);
                for s in [a, k] {
                    mix(&mut fact, s);
                    let seen = outline.hierarchy.get(d).and_then(|x| x.supertypes.get(&s));
                    if let Some(&t) = seen {
                        fact.bytes(display_string(table, t, interner, program).as_bytes());
                        fact.sep();
                    }
                }
                add(a, fact);
            }
        }
        if class.modifiers.abstract_ || class.kind == ClassKind::Mixin {
            continue;
        }
        for &k in &supertypes {
            if !h.is_sdk(k) && !program.class(k).fields.is_empty() && !chain.contains(&k) {
                let mut fact = Fnv::default();
                fact.bytes(b"implements");
                mix(&mut fact, k);
                add(k, fact);
            }
        }
    }
    out
}
