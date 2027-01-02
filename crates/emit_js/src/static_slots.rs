//! Where the production profile keeps the static fields of a class or extension.
//!
//! The DDC contract defines them on the class: `dart.defineLazy(L.C, {get x()
//! {…}})`. A class is a function, and V8 turns a function whose accessor is
//! redefined into a dictionary, so the patched `defineLazyField`
//! (`sdk_patches.rs`) leaves the getter there after the first read: every
//! later read and write of `C.x` is a call. A static field with a literal
//! initializer needs no getter, but it stays a property of the class.
//!
//! `dart2js` never puts a static field on its class: fields and top-level
//! variables live in the same objects, under their own names
//! (`js_backend/namer.dart`, `globalPropertyNameForMember`). Production does
//! the same: the field is the property `C$x` of the library object, defined as
//! the top-level variables of the library are. The getter then becomes a data
//! property after the first read, and a field with a literal initializer
//! becomes a JavaScript variable (`flatten.rs`).
//!
//! A static field of an extension is already on the library object, as
//! `"E|x"`; here it is `E$x`.
//!
//! The name is an identifier, which the minifier shortens; a string key with a
//! character that Dart names do not have would stay long. `C$x` may also be the
//! name of a declaration of the library, or come from two fields (`x` of
//! `A$b` and `b$x` of `A`): such a field gets `$` after its name until no one
//! else has it. The names depend only on the declarations, so every round and
//! every module of an emission writes the same ones.
//!
//! What keeps the place it has in development: a `late` field without an
//! initializer (its accessors test a storage property), a field of a class
//! beside a setter that the program declares with its name (one property
//! defines the pair; an extension's setter is a function of its own) and an
//! `external` field.

use crate::ctx::{Ctx, MemberKind};
use dartforge_elements::model::{
    ClassId, ClassKind, FunctionElementId, FunctionRef, LibraryId, Program, VariableId, VariableRef,
};
use dartforge_frontend::ast;
use dartforge_intern::Interner;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

/// The static field, or the `values` of an enum, that a name belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Field(VariableId),
    Values(FunctionElementId),
}

/// The names of the static fields on the library objects.
#[derive(Default)]
pub struct StaticSlots {
    fields: HashMap<VariableId, String>,
    /// By the synthetic getter `values` of each enum.
    values: HashMap<FunctionElementId, String>,
    owners: HashMap<LibraryId, HashMap<String, Owner>>,
}

impl StaticSlots {
    pub fn new(program: &Program, interner: &Interner) -> StaticSlots {
        // Everything the emitter may define on a library object under a name
        // that is an identifier.
        let mut taken: Vec<HashSet<String>> = program
            .libraries
            .iter()
            .map(|library| {
                let names = library.declared.keys();
                names.map(|&n| interner.resolve(n).to_string()).collect()
            })
            .collect();
        for class in &program.classes {
            let name = interner.resolve(class.name).to_string();
            taken[class.library.0 as usize].insert(name);
        }
        let mut slots = StaticSlots::default();
        let mut owners: HashMap<LibraryId, HashMap<String, Owner>> = HashMap::default();
        let mut reserve = |library: LibraryId, of: &str, name: &str, owner: Owner| {
            let mut slot = format!("{of}${name}");
            while !taken[library.0 as usize].insert(slot.clone()) {
                slot.push('$');
            }
            owners
                .entry(library)
                .or_default()
                .insert(slot.clone(), owner);
            slot
        };
        let values = interner.lookup("values");
        for (i, class) in program.classes.iter().enumerate() {
            let class_name = interner.resolve(class.name);
            if class.kind == ClassKind::Enum
                && let Some(&getter) = values.and_then(|v| class.static_members.get(&v))
                && matches!(program.function(getter).node, FunctionRef::None)
                && program.function(getter).variable.is_none()
            {
                let slot = reserve(class.library, class_name, "values", Owner::Values(getter));
                slots.values.insert(getter, slot);
            }
            for &field in class.enum_constants.iter().chain(&class.fields) {
                let variable = program.variable(field);
                if !variable.static_
                    || written_first(program, field)
                    || variable.external
                    || setter_beside(program, interner, ClassId(i as u32), field)
                {
                    continue;
                }
                let name = interner.resolve(variable.name);
                let slot = reserve(class.library, class_name, name, Owner::Field(field));
                slots.fields.insert(field, slot);
            }
        }
        // The unnamed extensions of each library, in order.
        let mut unnamed: HashMap<LibraryId, usize> = HashMap::default();
        for extension in &program.extensions {
            let of = match extension.name {
                Some(name) => interner.resolve(name).to_string(),
                None => {
                    let index = unnamed.entry(extension.library).or_default();
                    *index += 1;
                    format!("_extension${}", *index - 1)
                }
            };
            for &field in &extension.fields {
                let variable = program.variable(field);
                if !variable.static_ || variable.external || written_first(program, field) {
                    continue;
                }
                let name = interner.resolve(variable.name);
                let slot = reserve(extension.library, &of, name, Owner::Field(field));
                slots.fields.insert(field, slot);
            }
        }
        slots.owners = owners;
        slots
    }

    /// What the property `name` of the object of `library` holds.
    pub fn owner(&self, library: LibraryId, name: &str) -> Option<Owner> {
        self.owners.get(&library)?.get(name).copied()
    }

    /// Every name, for the minifier.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.fields
            .values()
            .chain(self.values.values())
            .map(String::as_str)
    }
}

/// Whether the accessors of the static field `vid` test that it was written: a
/// `late` one without an initializer. With one, `late` changes nothing, since
/// every static field runs its initializer at the first read.
fn written_first(program: &Program, vid: VariableId) -> bool {
    let v = program.variable(vid);
    let VariableRef::Field {
        unit,
        member,
        index,
    } = v.node
    else {
        return v.late;
    };
    let ast::MemberKind::Field(list) = &program.unit(unit).ast.member(member).kind else {
        return v.late;
    };
    v.late && list.variables[index].initializer.is_none()
}

/// Whether `c` declares a static setter with the name of its final (or const)
/// static field `vid` (`static const f = 0; static set f(v) {…}`).
pub(crate) fn setter_beside(
    program: &Program,
    interner: &Interner,
    c: ClassId,
    vid: VariableId,
) -> bool {
    let v = program.variable(vid);
    (v.final_ || v.const_)
        && interner
            .lookup(&format!("{}_=", interner.resolve(v.name)))
            .and_then(|s| program.class(c).static_members.get(&s))
            // The implicit setter of the field has a variable.
            .is_some_and(|&s| program.function(s).variable.is_none())
}

impl Ctx<'_> {
    /// The [`StaticSlots`] of the program.
    pub fn static_slots(&self) -> &StaticSlots {
        self.static_slots
            .get_or_init(|| StaticSlots::new(self.program, self.interner))
    }

    /// The property of the library object that holds the static member `mk` of
    /// `c`; `None` when the class holds it: in development, over a runtime that
    /// this compiler does not emit (its lazy fields keep the getter), and for the
    /// members [`StaticSlots`] leaves there.
    pub fn static_slot(&self, c: ClassId, mk: MemberKind) -> Option<&str> {
        if !self.has_slots() {
            return None;
        }
        let slots = self.static_slots();
        let slot = match mk {
            MemberKind::Field(v) => slots.fields.get(&v),
            MemberKind::Getter(f) | MemberKind::Setter(f) => {
                match self.program.function(f).variable {
                    Some(v) => slots.fields.get(&v),
                    None => slots.values.get(&f),
                }
            }
            MemberKind::Method(_) => None,
        };
        slot.map(String::as_str)
    }

    /// The same for the static field `v` of an extension.
    pub fn extension_slot(&self, v: VariableId) -> Option<&str> {
        if !self.has_slots() {
            return None;
        }
        self.static_slots().fields.get(&v).map(String::as_str)
    }

    fn has_slots(&self) -> bool {
        self.production() && self.sdk.is_some()
    }
}
