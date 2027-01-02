//! The hashes of a library: content and public API.
//!
//! PLANO fixes the invalidation rule: the body changed and the API did not →
//! reanalyze and reemit **only** that library; the API changed → it and
//! whoever imports it.
//!
//! The API hash is **structural**: it walks the syntax tree and mixes in the
//! names, modifiers and written types of the public declarations and members
//! — never ranges of text. One extra `print("x")` inside a method shifts all
//! the following spans; if the hash looked at positions or slices, every
//! keystroke in a body would invalidate the dependents, which is exactly
//! what this item exists to avoid. Comments, whitespace and the order of
//! bodies do not show up.
//!
//! What a dependent sees through an initializer enters as the text of the
//! initializer itself — a range that only changes when it is edited:
//!
//! * the value of a `const` declaration: a dependent may use it in a constant
//!   context (`case`, annotation argument, the argument of an `assert`). Not the
//!   fields of the object: the JS of a dependent calls the constructor;
//! * the initializer of a variable without a written type, which *is* its type;
//! * the default values of parameters, which the forwarders of a `noSuchMethod`
//!   class repeat.
//!
//! A private top-level declaration (`_x`) enters only when something that
//! entered names it: `class C extends _Base`, `const c = _a`, `var x = _f()`. So
//! does a private field or method of a class, named by the type or the value of
//! another member (`final n = _m.length`, `C(this._x)`). They always enter when a
//! dependent has them: of a class that can be mixed in, of one with a `const`
//! constructor (the identity of a constant is made of its fields) and of what is
//! not a class. The others only matter to who has a class under that one, which
//! forwards them when it does not implement them: they have a digest of their
//! own, [`LibraryHashes::private`].
//!
//! The short tags mixed into the API hash (`"t:nome"`, `"d:classe"`…) are
//! only hash input; they are kept as they are so that the digests stay
//! stable.
use dartforge_diagnostics::Span;
use dartforge_elements::model::{LibraryId, Program, UnitId};
use dartforge_frontend::ast::{
    self, Ast, DeclKind, FunctionBody, MemberKind, Parameter, TypeKind, TypeParameter, VariableList,
};
use dartforge_intern::SymbolId;
use dartforge_types::js_annotations;
use std::collections::HashSet;

/// 64-bit FNV-1a: cheap and stable across runs (Rust's `DefaultHasher`
/// promises no stability across versions).
#[derive(Clone, Copy)]
pub struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    pub fn bytes(&mut self, b: &[u8]) {
        for x in b {
            self.0 ^= u64::from(*x);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    /// Separator mark, so that `ab` + `c` does not collide with `a` + `bc`.
    pub fn sep(&mut self) {
        self.bytes(&[0xff]);
    }
    pub fn bool(&mut self, b: bool) {
        self.bytes(&[u8::from(b)]);
    }
    pub fn num(&mut self, n: u64) {
        self.bytes(&n.to_le_bytes());
    }
    pub fn value(self) -> u64 {
        self.0
    }
}

/// The hashes of a library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LibraryHashes {
    pub content: u64,
    pub api: u64,
    /// The private members of its classes that are not in `api`: only the
    /// libraries with a class under one of these see them.
    pub private: u64,
}

/// Computes the hashes of a library (main unit, parts and patches, in
/// the order they are in the `Program`).
pub fn library_hashes(program: &Program, lib: LibraryId) -> LibraryHashes {
    let mut content = Fnv::default();
    let mut api = Fnv::default();
    // The language version changes the meaning of the text (wildcards, dot
    // shorthands, primary constructors) and can change without touching the
    // source, through the `package_config`'s `languageVersion`: it enters
    // both hashes.
    let version = program.library(lib).features.version();
    for h in [&mut content, &mut api] {
        h.num(u64::from(version.major) << 16 | u64::from(version.minor));
        h.sep();
    }
    let mut private = Private::default();
    // Until Dart 3.0 any class can be mixed in.
    let mixins = version < dartforge_frontend::LanguageVersion::new(3, 0);
    for &uid in &program.library(lib).units {
        let u = program.unit(uid);
        content.bytes(u.source.as_bytes());
        content.sep();
        let mut h = Hasher {
            source: &u.source,
            ast: &u.ast,
            f: &mut api,
            private: &mut private,
            program,
            constants: member_constants(&u.ast),
            mixins,
            unit: uid,
        };
        // Directives are part of the API: changing an import changes what the
        // library sees and what it reexports. They are short lines without a
        // body, so the text of the directive itself serves as canonical form.
        for d in &u.unit.directives {
            let t = h.slice(d.span.start, d.span.end).to_string();
            h.f.bytes(t.as_bytes());
            h.f.sep();
        }
        for &decl in &u.unit.declarations {
            h.decl(decl);
        }
    }
    // The private declarations named by what entered, then by them, and so on.
    loop {
        let before = (private.entered.len(), private.members.len());
        for &uid in &program.library(lib).units {
            let u = program.unit(uid);
            let mut h = Hasher {
                source: &u.source,
                ast: &u.ast,
                f: &mut api,
                private: &mut private,
                program,
                constants: member_constants(&u.ast),
                mixins,
                unit: uid,
            };
            for &decl in &u.unit.declarations {
                if h.waits(decl) && h.private.entered.insert((uid, decl)) {
                    h.tag("private");
                    h.signature(decl);
                }
            }
            h.named_members();
        }
        if (private.entered.len(), private.members.len()) == before {
            break;
        }
    }
    // Those nobody named: each one after its class.
    let mut alone = Fnv::default();
    let members = std::mem::take(&mut private.members);
    for (uid, class, member) in members {
        let u = program.unit(uid);
        let mut h = Hasher {
            source: &u.source,
            ast: &u.ast,
            f: &mut alone,
            private: &mut private,
            program,
            constants: member_constants(&u.ast),
            mixins,
            unit: uid,
        };
        h.text(class);
        h.member(member, false, true);
    }
    LibraryHashes {
        content: content.value(),
        api: api.value(),
        private: alone.value(),
    }
}

/// The private names that what entered the hash mentions, and the private
/// declarations that entered for it.
#[derive(Default)]
struct Private {
    named: HashSet<String>,
    entered: HashSet<(UnitId, ast::DeclId)>,
    /// The private members that wait to be named, with the name of their class.
    members: Vec<(UnitId, Span, ast::MemberId)>,
}

/// The names of the constants that the classes and extensions of a unit declare.
fn member_constants(ast: &Ast) -> HashSet<SymbolId> {
    let lists = ast.members.iter().filter_map(|m| match &m.kind {
        MemberKind::Field(list) if list.const_ => Some(list),
        _ => None,
    });
    lists
        .flat_map(|l| l.variables.iter().map(|v| v.name.sym))
        .collect()
}

/// Walks the tree mixing in only what is visible from outside.
struct Hasher<'a> {
    source: &'a str,
    ast: &'a Ast,
    f: &'a mut Fnv,
    private: &'a mut Private,
    program: &'a Program,
    /// The constants that are members of a class or extension of the unit: in an
    /// annotation of another member, the name is theirs before the library's.
    constants: HashSet<SymbolId>,
    /// Any class of the library can be mixed in.
    mixins: bool,
    unit: UnitId,
}

impl<'a> Hasher<'a> {
    /// A safe slice of the source (spans come from the lexer and may run past
    /// the end during error recovery).
    fn slice(&self, start: usize, end: usize) -> &'a str {
        let end = end.min(self.source.len());
        let start = start.min(end);
        self.source.get(start..end).unwrap_or("")
    }

    fn name(&mut self, n: &ast::Name) {
        self.text(n.span);
    }

    /// The text of `span`, with the private names in it.
    fn text(&mut self, span: Span) {
        let t = self.slice(span.start, span.end);
        self.f.bytes(t.as_bytes());
        self.f.sep();
        for word in t.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')) {
            if word.starts_with('_') && !self.private.named.contains(word) {
                self.private.named.insert(word.to_string());
            }
        }
    }

    fn expr(&mut self, e: ast::ExprId) {
        self.text(self.ast.expr(e).span);
    }

    /// The annotations that change how a dependent uses the declaration: those of
    /// JavaScript interop change how it calls it.
    fn metadata(&mut self, metadata: &[ast::Annotation]) {
        for m in metadata {
            let hidden = (m.name.first()).is_some_and(|n| self.constants.contains(&n.sym));
            if hidden || js_annotations::may_be_one(self.program, self.unit, m) {
                self.text(m.span);
            }
        }
    }

    fn tag(&mut self, s: &str) {
        self.f.bytes(s.as_bytes());
        self.f.sep();
    }

    /// Name of a declaration, to decide whether it is public.
    fn name_text(&self, n: &ast::Name) -> &'a str {
        self.slice(n.span.start, n.span.end)
    }

    fn is_private(&self, n: &ast::Name) -> bool {
        self.name_text(n).starts_with('_')
    }

    /// A written type, in the form it appears in the source (name,
    /// arguments, nullability), without depending on position.
    fn ty(&mut self, id: ast::TypeId) {
        let t = self.ast.ty(id);
        self.f.bool(t.nullable);
        match &t.kind {
            TypeKind::Named { name, args } => {
                self.tag("t:nome");
                for n in name.iter() {
                    self.name(n);
                }
                self.f.num(args.len() as u64);
                for &a in args.iter() {
                    self.ty(a);
                }
            }
            TypeKind::Void => self.tag("t:void"),
            TypeKind::Function {
                return_type,
                type_params,
                parameters,
            } => {
                self.tag("t:fn");
                self.opt_ty(*return_type);
                self.type_params(type_params);
                self.params(parameters);
            }
            TypeKind::Record { positional, named } => {
                self.tag("t:record");
                self.f.num(positional.len() as u64);
                for &p in positional.iter() {
                    self.ty(p);
                }
                for (n, ty) in named.iter() {
                    self.name(n);
                    self.ty(*ty);
                }
            }
        }
    }

    fn opt_ty(&mut self, id: Option<ast::TypeId>) {
        match id {
            Some(t) => self.ty(t),
            None => self.tag("t:ausente"),
        }
    }

    fn type_params(&mut self, ps: &[TypeParameter]) {
        self.f.num(ps.len() as u64);
        for p in ps {
            self.name(&p.name);
            self.opt_ty(p.bound);
        }
    }

    /// Formal parameters: what a caller needs to know, and the default values,
    /// which a `noSuchMethod` forwarder of another library repeats.
    fn params(&mut self, ps: &[Parameter]) {
        self.f.num(ps.len() as u64);
        for p in ps {
            if let Some(d) = p.default_value {
                self.expr(d);
            }
            self.f.num(match p.kind {
                ast::ParameterKind::Required => 0,
                ast::ParameterKind::Optional => 1,
                ast::ParameterKind::Named => 2,
            });
            self.f.bool(p.required);
            self.f.bool(p.covariant);
            self.f.bool(p.this_);
            self.f.bool(p.super_);
            self.f.bool(p.default_value.is_some());
            match &p.name {
                Some(n) => self.name(n),
                None => self.tag("p:sem-nome"),
            }
            self.opt_ty(p.ty);
            self.type_params(&p.function_type_params);
            if let Some(fp) = &p.function_parameters {
                self.tag("p:fn");
                self.f.bool(p.function_nullable);
                self.params(fp);
            }
        }
    }

    /// Signature of a function/method/getter/setter/operator.
    fn function(&mut self, fid: ast::FunctionId) {
        let f = self.ast.function(fid);
        self.f.num(match f.kind {
            ast::FunctionKind::Function => 0,
            ast::FunctionKind::Getter => 1,
            ast::FunctionKind::Setter => 2,
            ast::FunctionKind::Operator => 3,
        });
        self.f.bool(f.external);
        self.f.bool(f.static_);
        // The `async`/`sync*` modifier changes the return type seen from
        // outside (`Future`, `Stream`, `Iterable`), so it counts as
        // signature.
        self.f.num(match f.modifier {
            ast::AsyncModifier::None => 0,
            ast::AsyncModifier::Async => 1,
            ast::AsyncModifier::AsyncStar => 2,
            ast::AsyncModifier::SyncStar => 3,
        });
        // Having a body or not is visible (abstract/external vs concrete).
        self.f.bool(matches!(f.body, FunctionBody::Empty));
        self.opt_ty(f.return_type);
        self.type_params(&f.type_params);
        match &f.parameters {
            Some(ps) => self.params(ps),
            None => self.tag("f:sem-lista"),
        }
    }

    /// Variable/field declarations: modifiers, type and names. `private`: the
    /// private ones too. The initializer enters when a dependent sees it: it
    /// gives the type or the value of a constant.
    fn variables(&mut self, list: &VariableList, prefix: &str, private: bool) {
        let visible = list.ty.is_none() || list.const_;
        let mut any = false;
        for v in list.variables.iter() {
            if !private && self.is_private(&v.name) {
                continue;
            }
            if !any {
                self.tag(prefix);
                self.f.bool(list.external);
                self.f.bool(list.static_);
                self.f.bool(list.abstract_);
                self.f.bool(list.covariant);
                self.f.bool(list.late);
                self.f.bool(list.final_);
                self.f.bool(list.const_);
                self.f.bool(list.var_);
                self.opt_ty(list.ty);
                any = true;
            }
            self.name(&v.name);
            self.f.bool(v.initializer.is_some());
            if visible && let Some(e) = v.initializer {
                self.expr(e);
            }
        }
    }

    /// The public part of a top-level declaration.
    fn decl(&mut self, decl: ast::DeclId) {
        match (&self.ast.decl(decl).kind, self.private_name(decl)) {
            (DeclKind::Variables(list), _) => {
                let list: &'a VariableList = list;
                self.metadata(&self.ast.decl(decl).metadata);
                self.variables(list, "d:var", false);
            }
            (_, None) => self.signature(decl),
            (_, Some(_)) => {}
        }
    }

    /// The name of a private declaration; of variables, the first private one.
    fn private_name(&self, decl: ast::DeclId) -> Option<&'a str> {
        let name = match &self.ast.decl(decl).kind {
            DeclKind::Function(f) => self.ast.function(*f).name?,
            DeclKind::Variables(list) => {
                return (list.variables.iter().map(|v| self.name_text(&v.name)))
                    .find(|n| n.starts_with('_'));
            }
            DeclKind::Class(x) => x.name,
            DeclKind::Mixin(x) => x.name,
            DeclKind::Enum(x) => x.name,
            // No name is written to use an extension: it always enters.
            DeclKind::Extension(_) => return None,
            DeclKind::ExtensionType(x) => x.name,
            DeclKind::Typedef(x) => x.name,
        };
        self.is_private(&name).then(|| self.name_text(&name))
    }

    /// Is `decl` a private declaration that something in the hash names?
    fn waits(&self, decl: ast::DeclId) -> bool {
        match &self.ast.decl(decl).kind {
            DeclKind::Variables(list) => (list.variables.iter())
                .map(|v| self.name_text(&v.name))
                .any(|n| n.starts_with('_') && self.private.named.contains(n)),
            _ => self
                .private_name(decl)
                .is_some_and(|n| self.private.named.contains(n)),
        }
    }

    /// Everything a dependent can see of a top-level declaration.
    fn signature(&mut self, decl: ast::DeclId) {
        let d = self.ast.decl(decl);
        self.metadata(&d.metadata);
        match &d.kind {
            DeclKind::Function(fid) => {
                let f = self.ast.function(*fid);
                let Some(name) = f.name else { return };
                self.tag("d:fn");
                self.name(&name);
                self.function(*fid);
            }
            DeclKind::Variables(list) => self.variables(list, "d:var", true),
            DeclKind::Class(c) => {
                self.tag("d:classe");
                self.name(&c.name);
                let m = c.modifiers;
                for b in [
                    m.abstract_,
                    m.base,
                    m.interface,
                    m.final_,
                    m.sealed,
                    m.mixin,
                    c.mixin_application,
                ] {
                    self.f.bool(b);
                }
                self.type_params(&c.type_params);
                self.opt_ty(c.extends);
                self.types(&c.with);
                self.types(&c.implements);
                let mixed_in = c.modifiers.mixin;
                let constant = (c.members.iter()).any(
                    |&m| matches!(&self.ast.member(m).kind, MemberKind::Constructor(k) if k.const_),
                );
                if mixed_in || constant || self.mixins {
                    self.members(&c.members, mixed_in);
                } else {
                    self.class_members(c.name.span, &c.members);
                }
            }
            DeclKind::Mixin(mx) => {
                self.tag("d:mixin");
                self.name(&mx.name);
                self.f.bool(mx.base);
                self.type_params(&mx.type_params);
                self.types(&mx.on);
                self.types(&mx.implements);
                self.members(&mx.members, true);
            }
            DeclKind::Enum(e) => {
                self.tag("d:enum");
                self.name(&e.name);
                self.type_params(&e.type_params);
                self.types(&e.with);
                self.types(&e.implements);
                // The name and order of the constants are API (the index is observable).
                self.f.num(e.constants.len() as u64);
                for c in &e.constants {
                    self.name(&c.name);
                }
                self.members(&e.members, false);
            }
            DeclKind::Extension(e) => {
                self.tag("d:extension");
                if let Some(n) = e.name {
                    self.name(&n);
                }
                self.type_params(&e.type_params);
                self.ty(e.on);
                self.members(&e.members, false);
            }
            DeclKind::ExtensionType(e) => {
                self.tag("d:extension-type");
                self.name(&e.name);
                self.f.bool(e.const_);
                if let Some(c) = e.constructor {
                    self.name(&c);
                }
                self.type_params(&e.type_params);
                self.ty(e.representation_type);
                self.name(&e.representation_name);
                self.types(&e.implements);
                self.members(&e.members, false);
            }
            DeclKind::Typedef(t) => {
                self.tag("d:typedef");
                self.name(&t.name);
                self.type_params(&t.type_params);
                match &t.kind {
                    ast::TypedefKind::Alias(ty) => self.ty(*ty),
                    ast::TypedefKind::Legacy {
                        return_type,
                        parameters,
                    } => {
                        self.opt_ty(*return_type);
                        self.params(parameters);
                    }
                }
            }
        }
    }

    fn types(&mut self, ts: &[ast::TypeId]) {
        self.f.num(ts.len() as u64);
        for &t in ts {
            self.ty(t);
        }
    }

    /// Members of a class, mixin, enum, extension or extension type. `mixed_in`:
    /// the bodies that call `super` enter, because whoever mixes it in must have
    /// what they call.
    fn members(&mut self, members: &[ast::MemberId], mixed_in: bool) {
        for &m in members {
            self.member(m, mixed_in, true);
        }
    }

    /// The members of a class that is only extended or implemented: its private
    /// fields and methods wait to be named. A constructor enters, whatever its
    /// name: a class without one has another.
    fn class_members(&mut self, class: Span, members: &[ast::MemberId]) {
        for &m in members {
            if self.private_members(m).next().is_some() {
                self.private.members.push((self.unit, class, m));
            }
            let public = match &self.ast.member(m).kind {
                MemberKind::Constructor(_) => true,
                MemberKind::Method(_) => self.private_members(m).next().is_none(),
                MemberKind::Field(list) => {
                    (list.variables.iter()).any(|v| !self.is_private(&v.name))
                }
            };
            if public {
                self.member(m, false, false);
            }
        }
    }

    /// The private names that a field or method declares.
    fn private_members(&self, m: ast::MemberId) -> impl Iterator<Item = &'a str> {
        let ast: &'a Ast = self.ast;
        let (method, fields): (Option<&ast::Name>, &'a [ast::Variable]) = match &ast.member(m).kind
        {
            MemberKind::Method(f) => (ast.function(*f).name.as_ref(), &[]),
            MemberKind::Field(list) => (None, &list.variables),
            MemberKind::Constructor(_) => (None, &[]),
        };
        let source = self.source;
        (method.into_iter())
            .chain(fields.iter().map(|v| &v.name))
            .map(move |n| source.get(n.span.start..n.span.end).unwrap_or(""))
            .filter(|n| n.starts_with('_'))
    }

    /// The members of this unit that were waiting and that something named.
    fn named_members(&mut self) {
        let (named, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.private.members)
            .into_iter()
            .partition(|&(u, _, m)| {
                u == self.unit
                    && self
                        .private_members(m)
                        .any(|n| self.private.named.contains(n))
            });
        self.private.members = waiting;
        for (_, class, m) in named {
            self.tag("private member");
            self.text(class);
            self.member(m, false, true);
        }
    }

    /// A member; of a list of fields, with the private ones when `private`.
    fn member(&mut self, member: ast::MemberId, mixed_in: bool, private: bool) {
        let m = self.ast.member(member);
        self.metadata(&m.metadata);
        match &m.kind {
            MemberKind::Method(fid) => {
                let f = self.ast.function(*fid);
                let Some(name) = f.name else { return };
                self.tag("m:metodo");
                self.name(&name);
                self.function(*fid);
                let body = match f.body {
                    FunctionBody::Block(s) => Some(self.ast.stmt(s).span),
                    FunctionBody::Expression(e) => Some(self.ast.expr(e).span),
                    FunctionBody::Empty | FunctionBody::Native(_) => None,
                };
                if let Some(body) = body.filter(|_| mixed_in)
                    && self.slice(body.start, body.end).contains("super")
                {
                    self.text(body);
                }
            }
            MemberKind::Constructor(c) => {
                self.tag("m:ctor");
                match &c.name {
                    Some(n) => self.name(n),
                    None => self.tag("m:sem-nome"),
                }
                self.f.bool(c.external);
                self.f.bool(c.const_);
                self.f.bool(c.factory);
                self.f.bool(c.redirect.is_some());
                if let Some(r) = &c.redirect {
                    self.ty(r.ty);
                    if let Some(n) = r.constructor {
                        self.name(&n);
                    }
                }
                self.params(&c.parameters);
                // A `const` constructor is evaluated by its callers: the
                // initializer list enters through the text of each one.
                if c.const_ {
                    for i in c.initializers.iter() {
                        let s = match i {
                            ast::Initializer::Field { span, .. }
                            | ast::Initializer::Super { span, .. }
                            | ast::Initializer::Redirect { span, .. }
                            | ast::Initializer::Assert { span, .. } => *span,
                        };
                        self.text(s);
                    }
                }
            }
            MemberKind::Field(list) => self.variables(list, "m:campo", private),
        }
    }
}
