//! `@JSExport`, `createJSInteropWrapper`, `createDartExport` and
//! `createStaticInteropMock` (`export_checker.dart` and
//! `static_interop_mock_validator.dart`).

use super::*;

/// A member that an object of JavaScript may show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    /// A method, or a written getter or setter.
    Function(FunctionElementId),
    Field(VariableId),
}

/// The members of an exported class by the name that JavaScript sees.
type Exported = Vec<(String, Vec<Member>)>;

enum Status {
    NotMarked,
    /// It has errors of its own.
    Wrong,
    Exportable(Exported),
}

#[derive(Default)]
pub(super) struct Exports {
    status: HashMap<ClassId, Rc<Status>>,
    /// The classes with an annotated member, and whether the last one may be
    /// exported: it decides, as in the SDK.
    marked: HashMap<ClassId, bool>,
    /// The extensions of each `@staticInterop` class of the program.
    extensions: Option<HashMap<ClassId, Vec<ExtensionId>>>,
}

impl Checks<'_> {
    /// The annotations of the members of `lib`, and then its classes.
    pub(super) fn exported_members(&mut self, lib: LibraryId) {
        let index = self.program.index();
        let l = lib.0 as usize;
        let functions = (index.library_functions[l].iter())
            .filter(|f| self.program.function(**f).variable.is_none())
            .map(|f| Member::Function(*f));
        let members: Vec<Member> = functions
            .chain(index.library_variables[l].iter().map(|v| Member::Field(*v)))
            .collect();
        for m in members {
            if !self.member_marks(m).has(EXPORT) {
                continue;
            }
            let (class, extension) = match m {
                Member::Function(f) => {
                    let f = self.program.function(f);
                    (f.class, f.extension)
                }
                Member::Field(v) => {
                    let v = self.program.variable(v);
                    (v.class, v.extension)
                }
            };
            let of_type = class.filter(|c| self.program.class(*c).kind == ClassKind::ExtensionType);
            if self.is_exportable(m) && extension.is_none() && of_type.is_none() {
                if let Some(c) = class {
                    self.exports.marked.insert(c, true);
                }
                continue;
            }
            // `new C()` has no name, and SDK 3.6.2 accepts it.
            let constructor = matches!(m, Member::Function(f)
                if self.program.function(f).kind == FunctionKind::Constructor && !self.program.function(f).factory);
            if constructor && !self.newer {
                continue;
            }
            let own = match self.member_name(m) {
                "" => "<unnamed>",
                n => n,
            };
            let prefix = match (extension, of_type) {
                (Some(e), _) => {
                    let name = self.program.extension(e).name;
                    Some(name.map_or("_extension#0", |n| self.name(n)))
                }
                (_, Some(c)) => Some(self.name(self.program.class(c).name)),
                _ => None,
            };
            let name = prefix.map_or_else(|| own.to_string(), |p| format!("{p}|{own}"));
            let place = match m {
                Member::Function(f) => self.function_place(f),
                Member::Field(v) => self.variable_place(v),
            };
            if let Some((unit, span)) = place {
                self.report(unit, span, format!("Member '{name}' is not a concrete instance member or declares type parameters, and therefore can't be exported."));
            }
            if let Some(c) = class {
                self.exports.marked.insert(c, false);
            }
        }
        for &c in &index.library_classes[l] {
            let class = self.program.class(c);
            if class.decl.is_some() && class.kind != ClassKind::ExtensionType {
                self.export_status(c);
            }
        }
    }

    fn member_marks(&self, m: Member) -> Marks {
        match m {
            Member::Function(f) => self.function_marks(f),
            Member::Field(v) => self.variable_marks(v),
        }
    }

    fn member_name(&self, m: Member) -> &str {
        match m {
            Member::Function(f) => self
                .name(self.program.function(f).name)
                .trim_end_matches("_="),
            Member::Field(v) => self.name(self.program.variable(v).name),
        }
    }

    fn member_class(&self, m: Member) -> Option<ClassId> {
        match m {
            Member::Function(f) => self.program.function(f).class,
            Member::Field(v) => self.program.variable(v).class,
        }
    }

    /// A concrete member of an instance, without type parameters of its own.
    fn is_exportable(&self, m: Member) -> bool {
        match m {
            Member::Function(id) => {
                let f = self.program.function(id);
                f.class.is_some()
                    && !f.abstract_
                    && !f.static_
                    && !f.factory
                    && !f.external
                    && matches!(
                        f.kind,
                        FunctionKind::Function | FunctionKind::Getter | FunctionKind::Setter
                    )
                    && self.outline.functions[id.0 as usize].type_params.is_empty()
            }
            Member::Field(id) => {
                let v = self.program.variable(id);
                let abstract_ = v.getter.is_some_and(|g| self.program.function(g).abstract_);
                v.class.is_some()
                    && !v.static_
                    && !v.external
                    && !abstract_
                    && matches!(v.node, VariableRef::Field { .. })
            }
        }
    }

    fn is_getter(&self, m: Member) -> bool {
        match m {
            Member::Function(f) => self.program.function(f).kind == FunctionKind::Getter,
            Member::Field(_) => true,
        }
    }

    fn is_setter(&self, m: Member) -> bool {
        match m {
            Member::Function(f) => self.program.function(f).kind == FunctionKind::Setter,
            Member::Field(v) => !self.program.variable(v).final_,
        }
    }

    /// The members of `c` and of its superclasses, each with the ones that
    /// override it applied (`_collectOverrides`).
    fn overrides(&self, c: ClassId, depth: usize) -> Vec<(String, Member)> {
        let program = self.program;
        let class = program.class(c);
        let mut out = match class.supertype_class {
            Some(s) if depth < 256 && Some(program.class(s).library) != program.core => {
                self.overrides(s, depth + 1)
            }
            _ => Vec::new(),
        };
        let mut add = |c: ClassId| {
            let class = program.class(c);
            let mut functions: Vec<FunctionElementId> = (class.instance_members.values())
                .copied()
                .filter(|f| program.function(*f).variable.is_none())
                .collect();
            functions.sort_unstable();
            let members = (functions.into_iter().map(Member::Function))
                .chain(class.fields.iter().map(|v| Member::Field(*v)));
            for m in members.filter(|m| self.is_exportable(*m)) {
                let name = self.member_name(m);
                let mut set = |key: String| match out.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, old)) => *old = m,
                    None => out.push((key, m)),
                };
                let field = matches!(m, Member::Field(_));
                if self.is_setter(m) {
                    set(format!("{name}="));
                }
                if field || !self.is_setter(m) {
                    set(name.to_string());
                }
            }
        };
        for m in &class.mixin_classes {
            add(*m);
        }
        if class.kind != ClassKind::MixinApplication {
            add(c);
        }
        out
    }

    /// `ExportChecker.visitClass`, once for each class.
    fn export_status(&mut self, c: ClassId) -> Rc<Status> {
        if let Some(s) = self.exports.status.get(&c) {
            return s.clone();
        }
        let of_class = self.class_marks(c).has(EXPORT);
        let marked = self.exports.marked.get(&c).copied();
        let status = if !of_class && marked != Some(true) {
            Status::NotMarked
        } else {
            match self.exported(c) {
                Status::Exportable(_) if marked == Some(false) => Status::Wrong,
                s => s,
            }
        };
        let status = Rc::new(status);
        self.exports.status.insert(c, status.clone());
        status
    }

    fn exported(&mut self, c: ClassId) -> Status {
        let mut exports: Exported = Vec::new();
        for (_, m) in self.overrides(c, 0) {
            let marks = self.member_marks(m);
            let of_class = (self.member_class(m)).is_some_and(|c| self.class_marks(c).has(EXPORT));
            if !marks.has(EXPORT) && !of_class {
                continue;
            }
            let name = if marks.export.is_empty() {
                self.member_name(m).to_string()
            } else {
                marks.export
            };
            match exports.iter_mut().find(|(n, _)| *n == name) {
                Some((_, members)) if members.contains(&m) => {}
                Some((_, members)) => members.push(m),
                None => exports.push((name, vec![m])),
            }
        }
        let class = self.name(self.program.class(c).name).to_string();
        let (unit, span) = self.class_place(c);
        if !self.class_marks(c).export.is_empty() {
            self.warn(unit, span, &format!("The value in the `@JSExport` annotation on the class or mixin '{class}' will be ignored."));
        }
        let mut wrong = false;
        for (name, members) in &exports {
            let fine = match members[..] {
                [_] => true,
                [a, b] => self.share_a_name(a, b) || self.share_a_name(b, a),
                _ => false,
            };
            if fine {
                continue;
            }
            let mut texts: Vec<String> = (members.iter())
                .map(|m| {
                    let of = self.member_class(*m);
                    let of = of.map_or("", |c| self.name(self.program.class(c).name));
                    format!("{of}.{}", self.member_name(*m))
                })
                .collect();
            texts.sort();
            let texts = texts.join(", ");
            self.report(
                unit,
                span,
                format!(
                    "The following class members collide with the same export '{name}': {texts}."
                ),
            );
            wrong = true;
        }
        if exports.is_empty() {
            self.report(unit, span, format!("Class '{class}' has no exportable members in the class or the inheritance chain."));
            wrong = true;
        }
        if wrong {
            Status::Wrong
        } else {
            Status::Exportable(exports)
        }
    }

    /// A getter with a setter, or a field with one of its accessors overridden.
    fn share_a_name(&self, a: Member, b: Member) -> bool {
        let strict_getter = |m| self.is_getter(m) && !self.is_setter(m);
        let strict_setter = |m| matches!(m, Member::Function(_)) && self.is_setter(m);
        if matches!(a, Member::Field(_)) && self.is_setter(a) {
            return (strict_getter(b) || strict_setter(b))
                && self.member_name(a) == self.member_name(b)
                && self.member_class(a) != self.member_class(b);
        }
        strict_getter(a) && strict_setter(b)
    }

    /// `_verifyExportable`: the class of an object given to JavaScript.
    pub(super) fn exportable(&mut self, t: TypeId, unit: UnitId, span: Span) -> Option<ClassId> {
        let text = self.text(t);
        let Type::Interface { class, .. } = *self.table().get(t) else {
            self.report(
                unit,
                span,
                format!("Type argument '{text}' needs to be an interface type."),
            );
            return None;
        };
        if self.class_marks(class).has(ANY_JS | STATIC | ANONYMOUS) {
            self.report(
                unit,
                span,
                format!("Type argument '{text}' needs to be a non-JS interop type."),
            );
            return None;
        }
        match *self.export_status(class) {
            Status::NotMarked => {
                let name = self.name(self.program.class(class).name).to_string();
                self.report(
                    unit,
                    span,
                    format!(
                        "Class '{name}' does not have a `@JSExport` on it or any of its members."
                    ),
                );
                None
            }
            Status::Wrong => None,
            Status::Exportable(_) => Some(class),
        }
    }

    // --- mocks -------------------------------------------------------------

    /// `createStaticInteropMock<mocked, dart>`.
    pub(super) fn mock(&mut self, mocked: TypeId, dart: TypeId, unit: UnitId, span: Span) {
        let class = self.exportable(dart, unit, span);
        let of = match *self.table().get(mocked) {
            Type::Interface { class, .. } => Some(class),
            _ => None,
        };
        let interop = match of.filter(|c| self.class_marks(*c).has(STATIC)) {
            Some(class) => Some(class),
            None => {
                let text = self.text(mocked);
                self.report(
                    unit,
                    span,
                    format!("Type argument '{text}' needs to be a `@staticInterop` type."),
                );
                None
            }
        };
        let interop = interop.filter(|_| self.at_its_bounds(mocked, unit, span));
        let bounded = self.at_its_bounds(dart, unit, span);
        let (Some(class), Some(interop), true) = (class, interop, bounded) else {
            return;
        };
        let status = self.export_status(class);
        let Status::Exportable(exports) = &*status else {
            return;
        };
        let name = self.name(self.program.class(class).name).to_string();
        for (export, wanted) in self.mocked_members(interop) {
            let members = (exports.iter())
                .find(|(n, _)| *n == export)
                .map_or(&[][..], |(_, m)| m);
            let method = |m: &Member| matches!(*m, Member::Function(f) if self.program.function(f).kind == FunctionKind::Function);
            if let Some(m) = members.first().filter(|m| method(m)) {
                if !wanted.iter().any(|w| self.implements(*m, *w)) {
                    self.missing(&name, &export, &wanted, unit, span);
                }
                continue;
            }
            let kind = |c: &Self, k: FunctionKind| -> Vec<FunctionElementId> {
                (wanted.iter().copied())
                    .filter(|w| c.wanted_kind(*w) == k)
                    .collect()
            };
            let (getters, setters) = (
                kind(self, FunctionKind::Getter),
                kind(self, FunctionKind::Setter),
            );
            let getter = members.iter().copied().find(|m| self.is_getter(*m));
            let setter = members.iter().copied().find(|m| self.is_setter(*m));
            let gets = getter.is_some_and(|m| getters.iter().any(|w| self.implements(m, *w)));
            let sets = setter.is_some_and(|m| setters.iter().any(|w| self.implements(m, *w)));
            if !gets && !sets {
                self.missing(&name, &export, &wanted, unit, span);
            } else if gets != sets && !getters.is_empty() && !setters.is_empty() {
                let (has, lacks, of) = if gets {
                    ("getter", "setter", &setters)
                } else {
                    ("setter", "getter", &getters)
                };
                let of = self.wanted_texts(of);
                self.report(unit, span, format!("Dart class '{name}' has a {has}, but does not have a {lacks} to implement any of the following extension member(s) with export name '{export}': {of}."));
            }
        }
    }

    fn missing(
        &mut self,
        name: &str,
        export: &str,
        wanted: &[FunctionElementId],
        unit: UnitId,
        span: Span,
    ) {
        let of = self.wanted_texts(wanted);
        self.report(unit, span, format!("Dart class '{name}' does not have any members that implement any of the following extension member(s) with export name '{export}': {of}."));
    }

    /// `_validateNoTypeParametersInTypeArgument`.
    fn at_its_bounds(&mut self, t: TypeId, unit: UnitId, span: Span) -> bool {
        let Type::Interface { class, args, .. } = self.table().get(t).clone() else {
            return true;
        };
        let params = &self.outline.classes[class.0 as usize].type_params;
        let fine = params.iter().zip(&args).all(|(p, a)| {
            matches!(self.table().get(*a), Type::Dynamic) || *a == self.table().param(*p).bound
        });
        if !fine {
            let text = self.text(t);
            self.report(unit, span, format!("Type argument '{text}' has type parameters that do not match their bound. createStaticInteropMock requires instantiating all type parameters to their bound to ensure mocking conformance."));
        }
        fine
    }

    /// The `external` members that the extensions of `c` and of its supertypes
    /// give it, by name in JavaScript.
    fn mocked_members(&mut self, c: ClassId) -> Vec<(String, Vec<FunctionElementId>)> {
        let program = self.program;
        if self.exports.extensions.is_none() {
            let mut all: HashMap<ClassId, Vec<ExtensionId>> = HashMap::new();
            for (i, e) in program.extensions.iter().enumerate() {
                if program.library(e.library).is_sdk {
                    continue;
                }
                if let Type::Interface { class, .. } =
                    *self.table().get(self.outline.extensions[i].on)
                    && self.class_marks(class).has(STATIC)
                {
                    (all.entry(class).or_default()).push(ExtensionId(i as u32));
                }
            }
            self.exports.extensions = Some(all);
        }
        let mut out: Vec<(String, Vec<FunctionElementId>)> = Vec::new();
        let mut seen = HashSet::new();
        let mut next = vec![c];
        while let Some(c) = next.pop() {
            if !seen.insert(c) {
                continue;
            }
            let extensions = (self.exports.extensions.as_ref())
                .and_then(|all| all.get(&c))
                .cloned()
                .unwrap_or_default();
            for e in extensions {
                let mut members: Vec<FunctionElementId> =
                    (program.extension(e).instance_members.values().copied()).collect();
                members.sort_unstable();
                for m in members {
                    let f = program.function(m);
                    if !f.external || f.kind == FunctionKind::Operator {
                        continue;
                    }
                    let marks = self.function_marks(m);
                    let name = if marks.js.is_empty() {
                        self.name(f.name).trim_end_matches("_=").to_string()
                    } else {
                        marks.js
                    };
                    match out.iter_mut().find(|(n, _)| *n == name) {
                        Some((_, l)) => l.push(m),
                        None => out.push((name, vec![m])),
                    }
                }
            }
            let class = program.class(c);
            next.extend(class.interface_classes.iter().rev());
            next.extend(class.mixin_classes.iter().rev());
            next.extend(class.supertype_class);
        }
        out
    }

    /// Whether the member of an extension is a method, a getter or a setter.
    fn wanted_kind(&self, id: FunctionElementId) -> FunctionKind {
        let f = self.program.function(id);
        match f.kind {
            FunctionKind::ImplicitAccessor => {
                let v = f.variable.map(|v| self.program.variable(v));
                if v.is_some_and(|v| v.setter == Some(id)) {
                    FunctionKind::Setter
                } else {
                    FunctionKind::Getter
                }
            }
            k => k,
        }
    }

    /// The function type of a method, or the type of an accessor, with each
    /// type parameter replaced by its bound.
    fn member_type(&mut self, id: FunctionElementId, setter: bool) -> TypeId {
        let data = &self.outline.functions[id.0 as usize];
        let kind = self.wanted_kind(id);
        let t = if kind == FunctionKind::Function {
            match self.table().get(data.signature).clone() {
                Type::Function {
                    ret,
                    positional,
                    optional,
                    named,
                    ..
                } => self.engine.table.intern(Type::Function {
                    type_params: Box::new([]),
                    ret,
                    positional,
                    optional,
                    named,
                    nullable: false,
                }),
                _ => data.signature,
            }
        } else if setter {
            (data.parameters.first()).map_or(self.engine.core.dynamic_, |p| p.ty)
        } else {
            data.return_type
        };
        self.at_bounds(t, id)
    }

    fn at_bounds(&mut self, t: TypeId, id: FunctionElementId) -> TypeId {
        let f = self.program.function(id);
        let of_owner: &[TypeParamId] = match (f.class, f.extension) {
            (_, Some(e)) => &self.outline.extensions[e.0 as usize].type_params,
            (Some(c), _) => &self.outline.classes[c.0 as usize].type_params,
            _ => &[],
        };
        let of_function = &self.outline.functions[id.0 as usize].type_params;
        let map: HashMap<TypeParamId, TypeId> = (of_owner.iter().chain(of_function.iter()))
            .map(|p| (*p, self.bound(*p)))
            .collect();
        dartforge_types::substitute(t, &map, self.engine.table)
    }

    /// `_implements`.
    fn implements(&mut self, m: Member, wanted: FunctionElementId) -> bool {
        let kind = self.wanted_kind(wanted);
        let setter = kind == FunctionKind::Setter;
        let fits = match kind {
            FunctionKind::Getter => self.is_getter(m),
            FunctionKind::Setter => self.is_setter(m),
            _ => matches!(m, Member::Function(_)),
        };
        if !fits {
            return false;
        }
        let own = match m {
            Member::Function(f) => self.member_type(f, setter),
            Member::Field(v) => {
                let variable = self.program.variable(v);
                let types = &self.outline.variables[v.0 as usize];
                let t =
                    (types.inferred.or(types.declared_type)).unwrap_or(self.engine.core.dynamic_);
                match variable.getter {
                    Some(g) => self.at_bounds(t, g),
                    None => t,
                }
            }
        };
        let wanted = self.member_type(wanted, setter);
        if setter {
            self.is_subtype(wanted, own)
        } else {
            self.is_subtype(own, wanted)
        }
    }

    fn wanted_texts(&mut self, wanted: &[FunctionElementId]) -> String {
        let mut texts: Vec<String> = Vec::new();
        for &w in wanted {
            let f = self.program.function(w);
            let extension = (f.extension)
                .and_then(|e| self.program.extension(e).name)
                .map_or("<unnamed>", |n| self.name(n))
                .to_string();
            let name = self.name(f.name).trim_end_matches("_=").to_string();
            let kind = self.wanted_kind(w);
            let t = self.member_type(w, kind == FunctionKind::Setter);
            let t = self.text(t);
            texts.push(match kind {
                FunctionKind::Getter => {
                    format!("{extension}.{name} (FunctionType({t} Function()))")
                }
                FunctionKind::Setter => {
                    format!("{extension}.{name}= (FunctionType(void Function({t})))")
                }
                _ => format!("{extension}.{name} (FunctionType({t}))"),
            });
        }
        texts.sort();
        texts.join(", ")
    }
}
