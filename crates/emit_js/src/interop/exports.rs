//! What a class exports to JavaScript (`ExportChecker`).

use super::{Check, ClassId, ClassKind, MemberKind, Span, UnitId, ast};
use dartforge_intern::SymbolId;
use rustc_hash::FxHashMap as HashMap;
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Default)]
pub(super) struct State {
    overrides: HashMap<ClassId, Rc<Overrides>>,
    exports: HashMap<ClassId, Rc<Exports>>,
}

/// The members of a class, inherited ones included, by name and whether they
/// are written to.
type Overrides = HashMap<(SymbolId, bool), Member>;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Member {
    owner: ClassId,
    name: SymbolId,
    pub(super) kind: Kind,
    pub(super) node: Node,
    /// The JavaScript property, when the member is exported.
    property: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Getter,
    Setter,
    Method,
    Field,
    FinalField,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Node {
    Function(UnitId, ast::FunctionId),
    Field(UnitId, ast::MemberId, usize),
}

impl Member {
    pub(super) fn is_getter(&self) -> bool {
        matches!(self.kind, Kind::Getter | Kind::Field | Kind::FinalField)
    }

    pub(super) fn is_setter(&self) -> bool {
        matches!(self.kind, Kind::Setter | Kind::Field)
    }

    /// Reads and does not write.
    fn only_reads(&self) -> bool {
        matches!(self.kind, Kind::Getter | Kind::FinalField)
    }

    fn may_share(&self, other: &Member) -> bool {
        // A field of which a subclass overrides one half.
        let field = |a: &Member, b: &Member| {
            a.kind == Kind::Field
                && (b.only_reads() || b.kind == Kind::Setter)
                && a.name == b.name
                && a.owner != b.owner
        };
        field(self, other)
            || field(other, self)
            || self.only_reads() && other.kind == Kind::Setter
            || other.only_reads() && self.kind == Kind::Setter
    }
}

/// What a class annotated with `@JSExport`, itself or a member, exports.
#[derive(Default)]
pub(super) struct Exports {
    /// By property: a method, or a getter and a setter, which may be one field.
    pub(super) members: BTreeMap<String, Vec<Member>>,
    problems: Vec<String>,
}

/// Whether a class can be given to `createDartExport` and the like.
pub(super) enum Status {
    /// Without the annotation.
    NotMarked,
    /// With an error of its own, or an annotation without a value here.
    Broken,
    Exports(Rc<Exports>),
}

pub(super) fn exportable_method(f: &ast::Function) -> bool {
    !f.static_
        && !f.external
        && f.type_params.is_empty()
        && f.kind != ast::FunctionKind::Operator
        && !matches!(f.body, ast::FunctionBody::Empty)
}

pub(super) fn exportable_field(v: &ast::VariableList) -> bool {
    !v.static_ && !v.abstract_ && !v.external
}

impl Check<'_> {
    pub(super) fn check_exports(&mut self, c: ClassId, u: UnitId, span: Span) {
        // An annotation only on members that cannot be exported does not count.
        if self.marked(c) != Some(true) {
            return;
        }
        for problem in &self.exports(c).problems {
            self.report(u, span, problem);
        }
    }

    pub(super) fn export_status(&mut self, c: ClassId) -> Status {
        match self.marked(c) {
            Some(false) => Status::NotMarked,
            None => Status::Broken,
            Some(true) => {
                let e = self.exports(c);
                if e.problems.is_empty() {
                    Status::Exports(e)
                } else {
                    Status::Broken
                }
            }
        }
    }

    /// Whether the class or a member of its own that can be exported has the
    /// annotation; `None` when an annotation has no value here.
    fn marked(&mut self, c: ClassId) -> Option<bool> {
        if self.is_sdk(c) {
            return Some(false);
        }
        let class = self.class_marks(c);
        if class.export {
            return Some(true);
        }
        let mut unknown = class.unknown;
        for (u, mid) in self.eval.program.class_members(c) {
            let ast = self.eval.ast(u);
            let member = ast.member(mid);
            let m = self.marks(u, &member.metadata);
            let exportable = match &member.kind {
                MemberKind::Method(f) => exportable_method(ast.function(*f)),
                MemberKind::Field(v) => exportable_field(v),
                MemberKind::Constructor(_) => false,
            };
            if m.export && exportable {
                return Some(true);
            }
            unknown |= m.unknown;
        }
        (!unknown).then_some(false)
    }

    /// `_collectOverrides`.
    fn overrides(&mut self, c: ClassId) -> Rc<Overrides> {
        if let Some(o) = self.exports.overrides.get(&c) {
            return o.clone();
        }
        // A cyclic hierarchy has its own error.
        self.exports.overrides.insert(c, Rc::default());
        let class = self.eval.program.class(c);
        let mut all = match class.supertype_class {
            Some(s) if !self.is_sdk(s) => (*self.overrides(s)).clone(),
            _ => Overrides::default(),
        };
        for &m in &class.mixin_classes {
            self.declare(m, &mut all);
        }
        self.declare(c, &mut all);
        let all = Rc::new(all);
        self.exports.overrides.insert(c, all.clone());
        all
    }

    /// Adds the members that `c` declares and that can be exported. The others
    /// do not hide an inherited one.
    fn declare(&mut self, c: ClassId, all: &mut Overrides) {
        if self.is_sdk(c) {
            return;
        }
        let names = self.eval.interner;
        let whole = self.class_marks(c).export;
        for (u, mid) in self.eval.program.class_members(c) {
            let ast = self.eval.ast(u);
            let member = ast.member(mid);
            let m = self.marks(u, &member.metadata);
            let mut add = |name: SymbolId, kind, node| {
                let property = (whole || m.export).then(|| {
                    if m.export_name.is_empty() {
                        names.resolve(name).to_owned()
                    } else {
                        m.export_name.clone()
                    }
                });
                let member = Member {
                    owner: c,
                    name,
                    kind,
                    node,
                    property,
                };
                if member.is_setter() {
                    all.insert((name, true), member.clone());
                }
                if member.kind != Kind::Setter {
                    all.insert((name, false), member);
                }
            };
            match &member.kind {
                MemberKind::Method(id) => {
                    let f = ast.function(*id);
                    if let Some(name) = f.name
                        && exportable_method(f)
                    {
                        let kind = match f.kind {
                            ast::FunctionKind::Getter => Kind::Getter,
                            ast::FunctionKind::Setter => Kind::Setter,
                            _ => Kind::Method,
                        };
                        add(name.sym, kind, Node::Function(u, *id));
                    }
                }
                MemberKind::Field(v) if exportable_field(v) => {
                    let kind = if v.final_ {
                        Kind::FinalField
                    } else {
                        Kind::Field
                    };
                    for (i, x) in v.variables.iter().enumerate() {
                        add(x.name.sym, kind, Node::Field(u, mid, i));
                    }
                }
                _ => {}
            }
        }
    }

    fn exports(&mut self, c: ClassId) -> Rc<Exports> {
        if let Some(e) = self.exports.exports.get(&c) {
            return e.clone();
        }
        let mut e = Exports::default();
        for m in self.overrides(c).values() {
            if let Some(property) = &m.property {
                let members = e.members.entry(property.clone()).or_default();
                // Both halves of a field are one member.
                if !members.contains(m) {
                    members.push(m.clone());
                }
            }
        }
        for (property, members) in &e.members {
            if let [_] = &members[..] {
                continue;
            }
            if let [a, b] = &members[..]
                && a.may_share(b)
            {
                continue;
            }
            let names = self.eval.interner;
            let mut labels: Vec<_> = (members.iter())
                .map(|m| format!("{}.{}", self.name(m.owner), names.resolve(m.name)))
                .collect();
            labels.sort_unstable();
            e.problems.push(format!(
                "The following class members collide with the same export '{property}': {}.",
                labels.join(", ")
            ));
        }
        // An enum always has the method that the front end gives it.
        let is_enum = self.eval.program.class(c).kind == ClassKind::Enum;
        if e.members.is_empty() && !is_enum {
            e.problems.push(format!(
                "Class '{}' has no exportable members in the class or the inheritance chain.",
                self.name(c)
            ));
        }
        let e = Rc::new(e);
        self.exports.exports.insert(c, e.clone());
        e
    }
}
