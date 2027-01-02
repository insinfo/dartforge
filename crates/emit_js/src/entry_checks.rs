//! Production: the functions that check their arguments on entry, because
//! JavaScript may call them with anything.
//!
//! A Dart function that JavaScript gets as it is, without `toJS`, is called with
//! any arguments, and its body trusts the declared types (docs/PENDENCIAS.md
//! JS58). As in `dart2js`, a function that the program uses as a value checks its
//! parameters (`_checksForFunction`, `ssa/builder.dart:2248`); here only when the
//! program has JavaScript to call it ([`crate::filter::Liveness::checks_arguments`]).
//! The check is the one of a cast: what the compiler supposes of the parameter is
//! what it supposes of `x as T`.
//!
//! A constructor and a member of an extension or of an extension type are not values
//! themselves: their tear-off is another function, which calls them, and it is the one
//! that checks ([`FnEmitter::tear_off_checks`]). A call of them pays nothing.
//!
//! Only where parameters are checked (`-O1` and `-O2`, or by a pragma): `-O3` trusts
//! the arguments, as `dart2js` does also with `toJS`.

use crate::body::FnEmitter;
use crate::checks::Checks;
use crate::filter::Callable;
use crate::js;
use crate::ty::Ty;
use dartforge_frontend::ast;

impl FnEmitter<'_, '_> {
    /// The checks of the parameters of `f`, already declared. A function or a method
    /// of the program has them in [`crate::own_sdk::user_covariance_checks`], with
    /// those of its covariant parameters.
    pub(crate) fn entry_checks(&self, f: Callable, params: &[ast::Parameter]) -> String {
        let ctx = self.ctx;
        let mut out = String::new();
        if params.is_empty() || !self.checks_entry(f) {
            return out;
        }
        let declared = match f {
            Callable::Member(m) => &ctx.outline.functions[m.0 as usize].parameters[..],
            Callable::Closure(..) | Callable::TearOff => &[],
        };
        let is_of_sdk = ctx.program.library(self.lib).is_sdk;
        for (i, p) in params.iter().enumerate() {
            let Some(local) = p.name.and_then(|n| self.param_local(n)) else {
                continue;
            };
            let ty = (declared.get(i)).map_or_else(|| local.ty.clone(), |d| ctx.ty_of(d.ty));
            // `own_sdk::covariance_checks` has those of the SDK.
            if crate::own_sdk::is_top(ctx, &ty) || is_of_sdk && ty.mentions_params() {
                continue;
            }
            out.push_str(&self.entry_check(self.own_type_parameters(f), &ty, &local.js));
            out.push_str(";\n");
        }
        out
    }

    /// The check of the argument `value`, whose parameter is a `ty`, in a function with
    /// the type parameters `own`. JavaScript gives no type argument: what a generic
    /// function gets from it in their place is not a type, and there is none to check
    /// with. One that was instantiated in Dart has them.
    fn entry_check(&self, own: &[(u32, String)], ty: &Ty, value: &str) -> String {
        let mut mentioned = Vec::new();
        ty.collect_params(&mut mentioned);
        let guard = match own.iter().find(|(id, _)| mentioned.contains(id)) {
            Some((_, t)) => format!("if ({t} != null && {t}[_as]) "),
            None => String::new(),
        };
        // Not [`FnEmitter::rti`]: in a constant the parameters of the function itself
        // stay open.
        format!("{guard}{}[_as]({value})", self.rti_unconst(ty))
    }

    /// [`Self::entry_check`] of a parameter of the function or method `f`.
    pub(crate) fn member_entry_check(&self, f: Callable, ty: &Ty, value: &str) -> String {
        self.entry_check(self.own_type_parameters(f), ty, value)
    }

    /// The checks of the function of type `ty` that is the tear-off of a constructor or
    /// of a member of an extension. `own` are its type parameters, which are in scope,
    /// and `value` gives the text of each argument: the positional ones, and after them
    /// the object of the named ones.
    pub(crate) fn tear_off_checks(
        &self,
        ty: &Ty,
        own: &[(u32, String)],
        value: &dyn Fn(usize) -> String,
    ) -> String {
        let ctx = self.ctx;
        let mut out = String::new();
        let Ty::Fn {
            pos, opt, named, ..
        } = ty
        else {
            return out;
        };
        if !self.checks_entry(Callable::TearOff) {
            return out;
        }
        for (i, t) in pos.iter().chain(opt).enumerate() {
            if crate::own_sdk::is_top(ctx, t) {
                continue;
            }
            let value = value(i);
            if i >= pos.len() {
                out.push_str(&format!("if ({value} !== void 0) "));
            }
            out.push_str(&self.entry_check(own, t, &value));
            out.push_str("; ");
        }
        for (name, t, required) in named {
            if crate::own_sdk::is_top(ctx, t) {
                continue;
            }
            // As the parameters are declared ([`FnEmitter::declare_params`]).
            let options = value(pos.len() + opt.len());
            let key = ctx.named_key(name);
            let given = format!("{options} && {}", js::has_named(&options, &key));
            let value = format!("{options}{}", js::prop_access(&key));
            if *required {
                let value = format!("{given} ? {value} : null");
                out.push_str(&self.entry_check(own, t, &value));
            } else {
                out.push_str(&format!("if ({given}) "));
                out.push_str(&self.entry_check(own, t, &value));
            }
            out.push_str("; ");
        }
        out
    }

    /// Whether `f`, which is being written, checks its parameters.
    pub(crate) fn checks_entry(&self, f: Callable) -> bool {
        // A tear-off has not the pragmas of what it calls, as in `dart2js`, nor those
        // of the function that writes it.
        let checks = match f {
            Callable::Member(m) => Checks::of_function(self.ctx, m),
            Callable::Closure(..) | Callable::TearOff => Checks::level_default(self.ctx),
        };
        checks.parameters && (self.ctx.filter).is_some_and(|l| l.checks_arguments(f))
    }

    /// The type parameters that a call of `f` gives, which come first in the list.
    fn own_type_parameters(&self, f: Callable) -> &[(u32, String)] {
        let ctx = self.ctx;
        let own = match f {
            Callable::Member(m) => ctx.outline.functions[m.0 as usize].type_params.len(),
            Callable::Closure(unit, f) => {
                let function = ctx.program.unit(unit).ast.function(f);
                function.type_params.len()
            }
            Callable::TearOff => 0,
        };
        &self.fn_type_params[..own.min(self.fn_type_params.len())]
    }
}

/// The body of an arrow function that gives `call`, after `checks`.
pub(crate) fn arrow_body(checks: &str, call: &str) -> String {
    if checks.is_empty() {
        call.to_string()
    } else {
        format!("{{ {checks}return {call}; }}")
    }
}
