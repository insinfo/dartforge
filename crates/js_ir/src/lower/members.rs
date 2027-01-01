//! Members that are not functions of the source: constructors, the ones the
//! language adds included, and the initializers of variables.

use super::*;
use crate::kernel::{ArgsId, Initializer};
use dartforge_elements::model::VariableRef;

impl<'a> Lower<'a> {
    pub(super) fn new(
        input: Input<'a>,
        owner: Owner,
        unit: UnitId,
        this_class: Option<ClassId>,
        return_type: TypeId,
    ) -> Lowered<Lower<'a>> {
        let types = input.bodies.units.get(unit.0 as usize);
        let mut body = Body::new(owner, unit, this_class);
        body.functions.push(Function {
            parent: None,
            modifier: ast::AsyncModifier::None,
            positional: List::EMPTY,
            required: 0,
            named: List::EMPTY,
            generic: false,
            return_type,
            emitted_type: return_type,
            body: None,
            uses_this: false,
        });
        Ok(Lower {
            input,
            ast: &input.program.unit(unit).ast,
            types: types.ok_or(Refusal("unit without types"))?,
            unit,
            body,
            function: FuncId(0),
            scopes: vec![Vec::new()],
            guards: Vec::new(),
            cascades: Vec::new(),
            targets: Vec::new(),
            loops: 0,
            tries: 0,
            catches: 0,
            return_type,
            uses_this: false,
        })
    }

    /// The body, once its statements are `s`.
    pub(super) fn finish(mut self, s: StmtId) -> Body {
        self.body.functions[0].body = Some(s);
        self.body.functions[0].uses_this = self.uses_this;
        self.body
    }
}

/// The initializer of a top-level variable or of a field; one without it has no
/// [`Body::value`]: the variable starts as `null`, or unset when it is `late`.
pub fn lower_field(input: Input<'_>, v: VariableId) -> Lowered<Body> {
    let element = input.program.variable(v);
    let (unit, list, index) = match element.node {
        VariableRef::TopLevel { unit, decl, index } => {
            match &input.program.unit(unit).ast.decl(decl).kind {
                ast::DeclKind::Variables(l) => (unit, l, index),
                _ => return refuse("variable without a declaration"),
            }
        }
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &input.program.unit(unit).ast.member(member).kind {
            ast::MemberKind::Field(l) => (unit, l, index),
            _ => return refuse("variable without a declaration"),
        },
        VariableRef::EnumConstant { .. } => return refuse("enum constant"),
        VariableRef::Representation { .. } => return refuse("extension type member"),
        VariableRef::None => return refuse("variable without a declaration"),
    };
    let this_class = element.class.filter(|_| !element.static_);
    let data = &input.outline.variables[v.0 as usize];
    let ty = data
        .declared_type
        .or(data.inferred)
        .ok_or(Refusal("variable without a type"))?;
    let mut l = Lower::new(input, Owner::Field(v), unit, this_class, ty)?;
    if element.external {
        return refuse("external variable");
    }
    if let Some(e) = list.variables[index].initializer {
        let span = input.program.unit(unit).ast.expr(e).span;
        if through_a_deferred_prefix(input, element.library, unit, span.start..span.end) {
            return refuse("deferred prefix");
        }
        l.body.value = Some(if element.const_ {
            l.constant(ConstValue::Opaque, Some(e), ty)
        } else {
            l.coerced(e, ty)?
        });
        l.body.functions[0].uses_this = l.uses_this;
    }
    Ok(l.body)
}

/// The constructor that the elements give to a class without one.
pub(super) fn synthetic_constructor(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
    let class = input.program.function(f).class;
    let class = class.ok_or(Refusal("constructor without a class"))?;
    let decl = input.program.class(class).decl;
    let unit = decl.ok_or(Refusal("constructor without a class"))?.unit;
    let owner = Owner::Function(f);
    let mut l = Lower::new(input, owner, unit, Some(class), input.core.void_)?;
    l.super_initializer(class, None, None, &[])?;
    let empty = l.body.add_stmt(Stmt::Empty);
    l.uses_this = true;
    Ok(l.finish(empty))
}

pub(super) fn constructor(
    input: Input<'_>,
    f: FunctionElementId,
    unit: UnitId,
    member: ast::MemberId,
) -> Lowered<Body> {
    let element = input.program.function(f);
    let class = element
        .class
        .ok_or(Refusal("constructor without a class"))?;
    match input.program.class(class).kind {
        ClassKind::ExtensionType => return refuse("extension type member"),
        ClassKind::Enum => return refuse("enum constructor"),
        _ => {}
    }
    let ast::MemberKind::Constructor(k) = &input.program.unit(unit).ast.member(member).kind else {
        return refuse("constructor without a declaration");
    };
    if k.external {
        return refuse("external constructor");
    }
    if k.factory && source_is_async(input.program, unit, k) {
        return refuse("async or generator");
    }
    let data = &input.outline.functions[f.0 as usize];
    let (this_class, ty) = if k.factory {
        (None, data.return_type)
    } else {
        (Some(class), input.core.void_)
    };
    let mut l = Lower::new(input, Owner::Function(f), unit, this_class, ty)?;
    l.parameters(&k.parameters, f, None)?;
    if k.factory {
        let body = match &k.redirect {
            Some(r) => l.redirect(r, k)?,
            None => l.function_body(&k.body)?,
        };
        return Ok(l.finish(body));
    }
    l.uses_this = true;
    l.initializers(class, k)?;
    // The body sees the fields that `this.x` and `super.x` name, not them.
    let hidden: Vec<SymbolId> = k
        .parameters
        .iter()
        .filter(|p| p.this_ || p.super_)
        .filter_map(|p| p.name.map(|n| n.sym))
        .collect();
    l.scopes[0].retain(|(n, _)| !hidden.contains(n));
    let body = match &k.body {
        ast::FunctionBody::Block(s) => l.stmt(*s)?,
        ast::FunctionBody::Empty => l.body.add_stmt(Stmt::Empty),
        ast::FunctionBody::Expression(_) => return refuse("constructor with an expression"),
        ast::FunctionBody::Native(_) => return refuse("native body"),
    };
    Ok(l.finish(body))
}

/// `async` on a factory is an error that the syntax keeps nowhere.
fn source_is_async(program: &Program, unit: UnitId, k: &ast::Constructor) -> bool {
    let ast::FunctionBody::Block(s) = k.body else {
        return false;
    };
    let unit = program.unit(unit);
    let before = unit.source[..unit.ast.stmt(s).span.start].trim_end();
    before.ends_with("async") || before.ends_with('*')
}

impl<'a> Lower<'a> {
    fn initializers(&mut self, class: ClassId, k: &'a ast::Constructor) -> Lowered<()> {
        let positional = self.body.functions[0].positional;
        let named = self.body.functions[0].named;
        let mut vars: Vec<VarId> = self.body.list(positional).to_vec();
        vars.extend(self.body.list(named));
        // The positional parameters come first in the source too.
        let parameters: Vec<(&ast::Parameter, VarId)> = k.parameters.iter().zip(vars).collect();
        for &(p, var) in &parameters {
            if p.this_ {
                let name = p.name.ok_or(Refusal("parameters without types"))?;
                let field = self.own_field(class, name.sym)?;
                let ty = self.body.var(var).ty;
                let value = self.read(var, ty, name.span.start as u32);
                let i = Initializer::Field { field, value };
                self.body.initializers.push(i);
            }
        }
        let supers: Vec<(&ast::Parameter, VarId)> =
            parameters.into_iter().filter(|(p, _)| p.super_).collect();
        let mut constructed = false;
        for i in k.initializers.iter() {
            match i {
                ast::Initializer::Field { name, value, .. } => {
                    let field = self.own_field(class, name.sym)?;
                    let to = self.variable_type(field)?;
                    let value = self.coerced(*value, to)?;
                    let i = Initializer::Field { field, value };
                    self.body.initializers.push(i);
                }
                ast::Initializer::Assert { .. } if !self.input.facts.asserts() => {}
                ast::Initializer::Assert {
                    condition, message, ..
                } => {
                    let condition = self.condition(*condition)?;
                    let message = message.map(|m| self.expr(m)).transpose()?;
                    let i = Initializer::Assert { condition, message };
                    self.body.initializers.push(i);
                }
                ast::Initializer::Super {
                    constructor,
                    arguments,
                    ..
                } => {
                    constructed = true;
                    self.super_initializer(class, *constructor, Some(arguments), &supers)?;
                }
                ast::Initializer::Redirect {
                    constructor,
                    arguments,
                    ..
                } => {
                    constructed = true;
                    let target = self
                        .find_constructor(class, *constructor)
                        .ok_or(Refusal("constructor not recorded"))?;
                    let source = self.arguments(arguments, true)?;
                    let args = self.initializer_args(&source);
                    let i = Initializer::Redirecting { target, args };
                    self.body.initializers.push(i);
                }
            }
        }
        if !constructed {
            self.super_initializer(class, None, None, &supers)?;
        }
        Ok(())
    }

    fn own_field(&self, class: ClassId, name: SymbolId) -> Lowered<VariableId> {
        let program = self.input.program;
        let mut fields = program.class(class).fields.iter().copied();
        fields
            .find(|&v| program.variable(v).name == name && !program.variable(v).static_)
            .ok_or(Refusal("initializer of an unknown field"))
    }

    fn find_constructor(
        &self,
        class: ClassId,
        name: Option<ast::Name>,
    ) -> Option<FunctionElementId> {
        let name = name.map(|n| n.sym);
        let interner = self.input.interner;
        let name = name.filter(|&n| interner.resolve(n) != "new");
        let name = name.or_else(|| interner.lookup(""))?;
        // An application has the constructors of its superclass.
        let (f, _) = self.input.program.constructor_or_forwarded(class, name)?;
        Some(f)
    }

    /// `super(…)`, written or not, and the arguments that `super.x` add.
    fn super_initializer(
        &mut self,
        class: ClassId,
        name: Option<ast::Name>,
        args: Option<&'a ast::Arguments>,
        supers: &[(&ast::Parameter, VarId)],
    ) -> Lowered<()> {
        // `Object` has no superclass.
        let Some(class) = self.input.program.class(class).supertype_class else {
            return Ok(());
        };
        let target = self.find_constructor(class, name);
        if target.is_none() && (name.is_some() || args.is_some_and(|a| !a.args.is_empty())) {
            return refuse("constructor not recorded");
        }
        let mut source = Vec::new();
        // They are reads of variables that nobody writes: first, so that no
        // argument has to move.
        for named in [false, true] {
            if named && let Some(args) = args {
                source.extend(self.arguments(args, true)?);
            }
            for &(p, var) in supers {
                if (p.kind == ast::ParameterKind::Named) != named {
                    continue;
                }
                let target = target.ok_or(Refusal("constructor not recorded"))?;
                let key = p.name.map(|n| n.sym).ok_or(Refusal("no name"))?;
                let at = source.len();
                if p.kind != ast::ParameterKind::Required
                    && !p.required
                    && p.default_value.is_none()
                    && self.has_default(target, named.then_some(key), at)
                {
                    return refuse("inherited default value");
                }
                let v = self.body.var(var);
                let (ty, offset) = (v.ty, v.offset);
                source.push((named.then_some(key), self.read(var, ty, offset)));
            }
        }
        let args = self.initializer_args(&source);
        self.body.initializers.push(Initializer::Super {
            class,
            target,
            args,
        });
        Ok(())
    }

    /// Whether omitting the parameter `name` of `f`, or the positional one `at`,
    /// gives a value that `f` or a superclass writes.
    fn has_default(&self, f: FunctionElementId, name: Option<SymbolId>, at: usize) -> bool {
        let FunctionRef::Constructor { unit, member } = self.input.program.function(f).node else {
            return true;
        };
        let ast = &self.input.program.unit(unit).ast;
        let ast::MemberKind::Constructor(k) = &ast.member(member).kind else {
            return true;
        };
        let p = match name {
            Some(n) => {
                (k.parameters.iter()).find(|p| p.external_name().is_some_and(|x| x.sym == n))
            }
            None => k.parameters.get(at),
        };
        // A `super.x` or a redirection may have it from further up.
        p.is_none_or(|p| p.default_value.is_some() || p.super_) || k.redirect.is_some()
    }

    /// The arguments of an initializer: what runs before them are other
    /// initializers.
    fn initializer_args(&mut self, source: &[(Option<SymbolId>, ExprId)]) -> ArgsId {
        let c = self.body.add_call_args(self.function, None, &[], source);
        for (var, value) in c.lets {
            let i = Initializer::Local { var, value };
            self.body.initializers.push(i);
        }
        c.args
    }

    /// The constructor that a call of `f` runs in the end
    /// (`RedirectingFactoryTarget`): the front end calls it directly.
    pub(super) fn effective_target(&self, f: FunctionElementId) -> Lowered<FunctionElementId> {
        let program = self.input.program;
        let mut f = f;
        // A cycle is an error already reported.
        for _ in 0..64 {
            let FunctionRef::Constructor { unit, member } = program.function(f).node else {
                return Ok(f);
            };
            let ast::MemberKind::Constructor(k) = &program.unit(unit).ast.member(member).kind
            else {
                return Ok(f);
            };
            let Some(r) = &k.redirect else {
                return Ok(f);
            };
            if dartforge_types::redirection::deferred_prefix(program, unit, r).is_some() {
                return refuse("redirecting factory to a deferred library");
            }
            let (class, name) =
                dartforge_types::redirection::class_and_constructor(program, unit, r)
                    .ok_or(Refusal("target of a redirecting factory"))?;
            let of = program.function(f).class;
            let generic = |c: ClassId| !program.class(c).type_params.is_empty();
            if generic(class) || of.is_none_or(generic) {
                return refuse("redirecting factory of a generic class");
            }
            self.supported_class(class)?;
            let target = self.find_constructor(class, name);
            f = target.ok_or(Refusal("target of a redirecting factory"))?;
            if program.function(f).class != Some(class) {
                return refuse("constructor of a mixin application");
            }
        }
        refuse("target of a redirecting factory")
    }

    /// `factory C(…) = D<…>.name;`, as `=> D<…>.name(…)`.
    fn redirect(&mut self, r: &'a ast::RedirectTarget, k: &'a ast::Constructor) -> Lowered<StmtId> {
        let program = self.input.program;
        if dartforge_types::redirection::deferred_prefix(program, self.unit, r).is_some() {
            return refuse("redirecting factory to a deferred library");
        }
        let (class, name) =
            dartforge_types::redirection::class_and_constructor(program, self.unit, r)
                .ok_or(Refusal("target of a redirecting factory"))?;
        self.supported_class(class)?;
        let target = self.find_constructor(class, name);
        let target = target.ok_or(Refusal("target of a redirecting factory"))?;
        let element = program.function(target);
        if element.class != Some(class) {
            return refuse("constructor of a mixin application");
        }
        let count = self.input.outline.classes[class.0 as usize]
            .type_params
            .len();
        let types: &[TypeId] = match self.ast.ty(r.ty).kind {
            _ if count == 0 => &[],
            // Without written ones the front end infers them.
            ast::TypeKind::Named { ref args, .. } if !args.is_empty() => {
                match self.get(self.annotation(r.ty)?) {
                    Type::Interface { class: c, args, .. }
                        if *c == class && args.len() == count =>
                    {
                        args
                    }
                    _ => return refuse("target of a redirecting factory"),
                }
            }
            _ => return refuse("target of a redirecting factory"),
        };
        let mut source = Vec::new();
        let positional = self.body.functions[0].positional;
        let named = self.body.functions[0].named;
        let mut vars: Vec<VarId> = self.body.list(positional).to_vec();
        vars.extend(self.body.list(named));
        for (at, (p, var)) in k.parameters.iter().zip(vars).enumerate() {
            let v = self.body.var(var);
            let (ty, offset, name) = (v.ty, v.offset, v.name);
            let name = name.filter(|_| p.kind == ast::ParameterKind::Named);
            if p.kind != ast::ParameterKind::Required
                && !p.required
                && self.has_default(target, name, at)
            {
                return refuse("inherited default value");
            }
            source.push((name, self.read(var, ty, offset)));
        }
        let c = self.body.add_call_args(self.function, None, types, &source);
        let (args, offset) = (c.args, r.span.start as u32);
        let call = if element.factory {
            Expr::StaticInvocation { target, args }
        } else {
            Expr::ConstructorInvocation { target, args }
        };
        let call = self.body.add_expr(call, self.return_type, offset);
        Ok(self.body.add_stmt(Stmt::Return(Some(call))))
    }
}
