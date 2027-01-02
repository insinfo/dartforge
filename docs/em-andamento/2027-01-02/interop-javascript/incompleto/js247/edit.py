"""edit.py: writes JS247 (part 1) over a/ (lote 5 v19 + lote6) into b/"""
import shutil,re
A='a/crates/'; B='b/crates/'
t={}
def f(p):
    if p not in t: t[p]=open(A+p).read()
    return t[p]
def sub(p,*pairs,n=1):
    s=f(p)
    for a,b in pairs:
        assert s.count(a)==n,(p,s.count(a),a[:120]); s=s.replace(a,b)
    t[p]=s
def sub1(p,a,b,after):
    s=f(p); i=s.index(after); j=s.index(a,i); t[p]=s[:j]+b+s[j+len(a):]
new=open('new/dynamic_uses.rs').read().replace('self.ctx.javascript_objects','self.ctx.javascript_functions')
new=new.replace('''        if !enabled(self.ctx) {
            return None;
        }
''','''        let sdk = self.ctx.sdk.as_ref()?;
        // The runtime also reads objects that are not of Dart.
        if !enabled(self.ctx) || sdk.runtime == Some(self.lib) {
            return None;
        }
''')
t['emit_js/src/dynamic_uses.rs']=new
# --- emit_js/lib.rs
L='emit_js/src/lib.rs'
sub(L,('pub mod ctx;\nmod deferred;\n','pub mod ctx;\nmod deferred;\npub mod dynamic_uses;\n'),
('''    /// The module of every library of the program, emitted this time or not.
    pub paths: std::sync::Arc<std::collections::BTreeSet<String>>,
}''','''    /// The module of every library of the program, emitted this time or not.
    pub paths: std::sync::Arc<std::collections::BTreeSet<String>>,
    /// The dynamic uses that the modules look up by symbol ([`dynamic_uses`]).
    pub dynamic_uses: dynamic_uses::Uses,
}'''),
('''        let emitted = module::emit_with_cache(&ctx, only, fragments.as_ref()).map_err(join)?;
        let (sdk, mut dartx) = own_sdk::emit_sdk_module(&ctx, fragments.as_ref());
''','''        let mut emitted = module::emit_with_cache(&ctx, only, fragments.as_ref()).map_err(join)?;
        let (sdk, mut dartx, sdk_uses) = own_sdk::emit_sdk_module(&ctx, fragments.as_ref());
'''),
('''        let bootstrap = own_sdk::bootstrap(&ctx, &dartx, late_fields);
        Ok(EmittedWithSdk {
            emitted,
            sdk,
            bootstrap,
            late_fields,
        })
''','''        let mut dynamic_uses = std::mem::take(&mut emitted.dynamic_uses);
        dynamic_uses::add(&mut dynamic_uses, &sdk_uses);
        if let Some(p) = part {
            dynamic_uses::add(&mut dynamic_uses, &p.dynamic_uses);
        }
        let mut bootstrap = own_sdk::bootstrap(&ctx, &dartx, late_fields);
        bootstrap.push_str(&dynamic_uses::definitions(&dynamic_uses));
        Ok(EmittedWithSdk {
            emitted,
            sdk,
            bootstrap,
            late_fields,
            dynamic_uses,
        })
'''),
('''    /// Whether the *bootstrap* defines `dart.lateFields`.
    pub late_fields: bool,
}''','''    /// Whether the *bootstrap* defines `dart.lateFields`.
    pub late_fields: bool,
    /// The dynamic uses whose symbols the *bootstrap* defines.
    pub dynamic_uses: dynamic_uses::Uses,
}'''),
('''    /// A module left out calls `dart.lateFields`, which the *bootstrap* defines
    /// on demand.
    pub late_fields: bool,
}''','''    /// A module left out calls `dart.lateFields`, which the *bootstrap* defines
    /// on demand.
    pub late_fields: bool,
    /// The dynamic uses of the modules left out.
    pub dynamic_uses: dynamic_uses::Uses,
}'''))
# --- module.rs
M='emit_js/src/module.rs'
sub(M,('''    /// Private descriptor guards required by emitted typed-array loop versions.
    pub typed_read_guard_libraries: RefCell<BTreeSet<u32>>,
}''','''    /// Private descriptor guards required by emitted typed-array loop versions.
    pub typed_read_guard_libraries: RefCell<BTreeSet<u32>>,
    /// The dynamic uses whose symbols the text cites ([`crate::dynamic_uses`]).
    pub dynamic_uses: RefCell<Uses>,
}'''),
('''            typed_read_guard_libraries: RefCell::new(BTreeSet::new()),
        }
    }
    pub fn use_sdk(''','''            typed_read_guard_libraries: RefCell::new(BTreeSet::new()),
            dynamic_uses: RefCell::new(Uses::new()),
        }
    }
    /// Notes the use `how` of the member `name`; gives the constant of its
    /// symbol.
    pub(crate) fn dynamic_use(&self, name: &str, how: Use) -> String {
        let constant = how.constant(name);
        let mut uses = self.dynamic_uses.borrow_mut();
        uses.entry(name.to_string()).or_default().insert(how);
        constant
    }
    pub fn use_sdk('''),
('''            .extend(other.typed_read_guard_libraries.borrow().iter().copied());
''','''            .extend(other.typed_read_guard_libraries.borrow().iter().copied());
        crate::dynamic_uses::add(
            &mut self.dynamic_uses.borrow_mut(),
            &other.dynamic_uses.borrow(),
        );
'''),
('''    pub typed_read_guard_libraries: BTreeSet<u32>,
}''','''    pub typed_read_guard_libraries: BTreeSet<u32>,
    pub dynamic_uses: Uses,
}'''),
('''            typed_read_guard_libraries: m.typed_read_guard_libraries.into_inner(),
''','''            typed_read_guard_libraries: m.typed_read_guard_libraries.into_inner(),
            dynamic_uses: m.dynamic_uses.into_inner(),
'''),
('''            .extend(self.typed_read_guard_libraries.iter().copied());
''','''            .extend(self.typed_read_guard_libraries.iter().copied());
        crate::dynamic_uses::add(&mut m.dynamic_uses.borrow_mut(), &self.dynamic_uses);
'''),
('''    let mut modules = Vec::new();
    let mut entry_ident = String::from("main");
''','''    let mut modules = Vec::new();
    let mut dynamic_uses = Uses::new();
    let mut entry_ident = String::from("main");
'''),
('''            let text = emit_group(ctx, &group, cache);
            modules.push((info.module_path.clone(), text));
''','''            let (text, uses) = emit_group(ctx, &group, cache);
            modules.push((info.module_path.clone(), text));
            crate::dynamic_uses::add(&mut dynamic_uses, &uses);
'''),
('''        paths: ctx.module_paths.clone(),
    })''','''        paths: ctx.module_paths.clone(),
        dynamic_uses,
    })'''),
('''fn emit_group(ctx: &Ctx, group: &[LibraryId], cache: Option<&RefCell<FragmentCache>>) -> String {
''','''/// The module of `group` and the dynamic uses it looks up.
fn emit_group(
    ctx: &Ctx,
    group: &[LibraryId],
    cache: Option<&RefCell<FragmentCache>>,
) -> (String, Uses) {
'''),
('''        js::string_literal(&info.ident),
        tracked.join(",\\n")
    ));
    out
}''','''        js::string_literal(&info.ident),
        tracked.join(",\\n")
    ));
    (out, m.dynamic_uses.into_inner())
}'''))
sub(M,('use crate::ctx::Ctx;\nuse crate::js::','use crate::ctx::Ctx;\nuse crate::dynamic_uses::{Use, Uses};\nuse crate::js::'))
s=f(M)
# the block that makes the signature lists goes before the declaration of the class
a=s.index("    // Production profile: only the entries that dynamic dispatch and the\n    // *tear-off* read (`Liveness::signature`)")
end="        .filter(|f| ctx.signature_live(&f.name))\n        .collect();\n"
b=s.index(end,a)+len(end); block=s[a:b]; s=s[:a]+s[b:]
k=s.index("    // Class declaration.\n    ext_methods.sort();")
stubs='''    if Some(c) != ctx.object && crate::dynamic_uses::enabled(ctx) {
        // The fields that a dynamic use finds under their own name.
        let plain: Vec<(String, Ty, bool)> = (fields_sig.iter())
            .filter(|f| !f.late && !f.helper)
            .map(|f| (f.name.clone(), f.ty.clone(), !f.final_))
            .collect();
        let members = crate::dynamic_uses::Members {
            methods: &method_sigs,
            getters: &getter_sigs,
            setters: &setter_sigs,
            fields: &plain,
            number: Some(c) == ctx.jsnumber,
        };
        let e = FnEmitter::new(ctx, m, unit, Some(c), false);
        for line in crate::dynamic_uses::stubs(&e, &members, |n| dynamic_member(n, &e, c)) {
            cw.line(&line);
        }
    }

'''
s=s[:k]+block+stubs+s[k:]
q="/// Public instance member names of supertypes that are native interfaces.\n"
assert s.count(q)==1
s=s.replace(q,'''/// The access from `this` to the member of the signature entry `name` of `c`
/// and the name a dynamic use gives it; `None` when that is a symbol (a private
/// name of the SDK).
fn dynamic_member(name: &str, e: &FnEmitter, c: ClassId) -> Option<(String, String)> {
    let key = sig_key(name, e, c);
    let private = name.starts_with('_') && !matches!(name, "_equals" | "_get" | "_set" | "_negate");
    if crate::own_sdk::is_native_class(e.ctx, c) && !name.starts_with(RAW_SIG_KEY) {
        return (!private).then(|| (key, js_member_name(name)));
    }
    match key.strip_prefix('[').and_then(|k| k.strip_suffix(']')) {
        Some(text) => crate::dynamic_uses::plain_name(text).map(|n| (key.clone(), n.to_string())),
        None => Some((format!(".{key}"), key)),
    }
}

'''+q)
t[M]=s
# --- own_sdk.rs (emit_js)
O='emit_js/src/own_sdk.rs'
sub(O,('''/// of each library → rti rules. Returns the text and the `dartx` names it uses
/// (for the *bootstrap*).
''','''/// of each library → rti rules. Returns the text, and the `dartx` names and the
/// dynamic uses it has (for the *bootstrap*).
'''),
(''') -> (String, BTreeSet<String>) {
    let libs = sdk_libraries(ctx);
    let Some(&first) = libs.first() else {
        return (String::new(), BTreeSet::new());
    };''',''') -> (String, BTreeSet<String>, crate::dynamic_uses::Uses) {
    let libs = sdk_libraries(ctx);
    let Some(&first) = libs.first() else {
        return Default::default();
    };'''),
('''    (out, dartx_names)
}''','''    (out, dartx_names, m.dynamic_uses.into_inner())
}'''))
# --- filter.rs, ctx.rs
sub('emit_js/src/filter.rs',('''    /// The short recipe id of each class (index: `ClassId`), when the
''','''    /// The dynamic uses of the member `name` (its JavaScript name) that the
    /// emission before this one had, for which a class writes stubs
    /// ([`crate::dynamic_uses`]). None by default.
    fn dynamic_uses(&self, _name: &str) -> Option<&BTreeSet<crate::dynamic_uses::Use>> {
        None
    }
    /// The short recipe id of each class (index: `ClassId`), when the
'''))
sub('emit_js/src/ctx.rs',('''    pub fn unanswered_selector(&self, name: &str) -> bool {
        let (names, nsm) = self.member_names.get_or_init(|| {
''','''    pub fn unanswered_selector(&self, name: &str) -> bool {
        !self.member_names().1 && !self.names_a_member(name)
    }

    /// Whether a class of the program (SDK included) has an instance member
    /// `name`.
    pub(crate) fn names_a_member(&self, name: &str) -> bool {
        let names = &self.member_names().0;
        let lookup = |n: &str| self.sym(n).is_some_and(|s| names.contains(&s));
        lookup(name) || lookup(&format!("{name}=")) || lookup(&format!("{name}_="))
    }

    /// The names of the instance members of the classes of the program, and
    /// whether one other than `Object` declares `noSuchMethod`.
    fn member_names(&self) -> &(HashSet<SymbolId>, bool) {
        self.member_names.get_or_init(|| {
'''),('''            (names, nsm)
        });
        if *nsm {
            return false;
        }
        let lookup = |n: &str| self.sym(n).is_some_and(|s| names.contains(&s));
        !lookup(name) && !lookup(&format!("{name}=")) && !lookup(&format!("{name}_="))
    }
''','''            (names, nsm)
        })
    }
'''),('''    /// Label of a pruned element for the *stub* (`dart_podado("…")`).
''','''    /// The dynamic uses of the member `name` that get stubs
    /// ([`crate::filter::Liveness::dynamic_uses`]).
    pub(crate) fn dynamic_uses(
        &self,
        name: &str,
    ) -> Option<&std::collections::BTreeSet<crate::dynamic_uses::Use>> {
        self.filter.and_then(|x| x.dynamic_uses(name))
    }

    /// Label of a pruned element for the *stub* (`dart_podado("…")`).
'''))
# --- body.rs
sub('emit_js/src/body.rs',('use crate::js::{self, Js, P_ASSIGN, P_COND, P_UNARY, Writer};\n','use crate::dynamic_uses::{Use, plain_name};\nuse crate::js::{self, Js, P_ASSIGN, P_COND, P_UNARY, Writer};\n'))
sub('emit_js/src/call.rs',('use crate::ctx::MemberKind;\n','use crate::ctx::MemberKind;\nuse crate::dynamic_uses::{Use, named_object, plain_name};\n'))
sub('emit_js/src/body.rs',('''        let Some(access) = access else {
            return Js::prim(match value {
                Some(v) => format!("dart.dput({}, {key}, {})", recv.code, v.code),
''','''        let Some(access) = access else {
            let (how, values) = match value {
                Some(v) => (Use::Set, vec![v.at(P_ASSIGN).into_owned()]),
                None => (Use::Get, Vec::new()),
            };
            let stub = plain_name(&key)
                .filter(|_| self.ctx.names_a_member(name))
                .and_then(|n| self.dynamic_use(recv, n, how, &values));
            if let Some(js) = stub {
                return js;
            }
            return Js::prim(match value {
                Some(v) => format!("dart.dput({}, {key}, {})", recv.code, v.code),
'''))
# --- call.rs
C='emit_js/src/call.rs'
sub(C,('''    /// Untyped arguments (dynamic call): (positional, named object, types).
    pub fn emit_args_plain(
        &mut self,
        arguments: &ast::Arguments,
    ) -> (Vec<String>, Option<String>, Vec<Ty>) {
''','''    /// Untyped arguments (dynamic call): (positional, named object, types).
    pub fn emit_args_plain(
        &mut self,
        arguments: &ast::Arguments,
    ) -> (Vec<String>, Option<String>, Vec<Ty>) {
        let (pos, named, tys) = self.emit_args_apart(arguments);
        let named = named_object(named.iter().map(|(n, v)| (n, v)));
        (pos, named, tys)
    }

    /// Like [`Self::emit_args_plain`], with the key and the value of each named
    /// argument.
    fn emit_args_apart(
        &mut self,
        arguments: &ast::Arguments,
    ) -> (Vec<String>, Vec<(String, String)>, Vec<Ty>) {
'''),
('''                    named.push(format!(
                        "{}: {}",
                        js::prop_key(&self.ctx.named_key(self.name(n.sym))),
                        value
                    ))
''','''                    named.push((self.ctx.named_key(self.name(n.sym)), value))
'''),
('''        let named_obj = if named.is_empty() {
            None
        } else {
            Some(format!("{{{}}}", named.join(", ")))
        };
        (pos, named_obj, tys)
    }
''','''        (pos, named, tys)
    }
'''),
('''        let (args, named, _) = self.emit_args_plain(arguments);
        let named_js = named.map(|n| format!(", {n}")).unwrap_or_default();
        let key = self.dynamic_member_key(name);
''','''        let (args, named, _) = self.emit_args_apart(arguments);
        let named_js = named_object(named.iter().map(|(n, v)| (n, v)))
            .map(|n| format!(", {n}"))
            .unwrap_or_default();
        let key = self.dynamic_member_key(name);
'''),
('''        if !arguments.type_args.is_empty() {
            let targs: Vec<String> = arguments
                .type_args
                .iter()
                .map(|t| self.rti(&self.resolve_type(*t)))
                .collect();
            return (
                Js::prim(format!(
                    "dart.dgsend({}, [{}], {}, [{}]{named_js})",
''','''        if arguments.type_args.is_empty()
            && self.ctx.names_a_member(name)
            && let Some(n) = plain_name(&key)
        {
            let positional = args.len();
            let (named, values): (Vec<String>, Vec<String>) = named.iter().cloned().unzip();
            let how = Use::Call { positional, named };
            if let Some(js) = self.dynamic_use(recv, n, how, &[args.clone(), values].concat()) {
                return (js, Ty::Dynamic);
            }
        }
        if !arguments.type_args.is_empty() {
            let targs: Vec<String> = arguments
                .type_args
                .iter()
                .map(|t| self.rti(&self.resolve_type(*t)))
                .collect();
            return (
                Js::prim(format!(
                    "dart.dgsend({}, [{}], {}, [{}]{named_js})",
'''))
# --- expr.rs: the operators of a dynamic receiver
X='emit_js/src/expr.rs'
sub(X,('''        if recv_ty.is_dynamic() && self.forced_ext.is_none() {
            return (
                Js::prim(format!("dart.dsend({}, '_get', [{}])", recv.code, idx.code)),
                Ty::Dynamic,
            );
        }
''','''        if recv_ty.is_dynamic() && self.forced_ext.is_none() {
            let values = [idx.at(P_ASSIGN).into_owned()];
            return (self.dynamic_operator(recv, "'_get'", &values), Ty::Dynamic);
        }
'''),
('''                if vty.is_dynamic() && self.forced_ext.is_none() {
                    return (
                        Js::prim(format!("dart.dsend({}, '_negate', [])", v.code)),
                        Ty::Dynamic,
                    );
                }
''','''                if vty.is_dynamic() && self.forced_ext.is_none() {
                    return (self.dynamic_operator(&v, "'_negate'", &[]), Ty::Dynamic);
                }
'''),
('''                if vty.is_dynamic() {
                    return (
                        Js::prim(format!("dart.dsend({}, '~', [])", v.code)),
                        Ty::Dynamic,
                    );
                }
''','''                if vty.is_dynamic() {
                    return (self.dynamic_operator(&v, "'~'", &[]), Ty::Dynamic);
                }
'''),
('''                if lt.is_dynamic() {
                    return (
                        Js::prim(format!(
                            "dart.dsend({}, {}, [{}])",
                            l.code,
                            js::string_literal(&crate::body::js_member_name(name)),
                            r.code
                        )),
                        Ty::Dynamic,
                    );
                }
''','''                if lt.is_dynamic() {
                    let key = js::string_literal(&crate::body::js_member_name(name));
                    let values = [r.at(P_ASSIGN).into_owned()];
                    return (self.dynamic_operator(&l, &key, &values), Ty::Dynamic);
                }
'''),
('''            let call = if dynamic {
                format!(
                    "dart.dsend({}, '_set', [{index}, {value}])",
                    recv.at(P_ASSIGN)
                )
            } else if member.is_some() {
                let access = self.member_access(recv_ty, "[]=", false);
                format!("{recv_js}{access}({index}, {value})")
''','''            let call = if dynamic {
                self.dynamic_operator(recv, "'_set'", &[index, value]).code
            } else if member.is_some() {
                let access = self.member_access(recv_ty, "[]=", false);
                format!("{recv_js}{access}({index}, {value})")
'''))
# --- production
P='emit_js_production/src/own_sdk.rs'
sub(P,('''fn names_of(e: &EmittedWithSdk, jobs: usize) -> SignatureNames {
    let texts: Vec<&str> = (e.emitted.modules.iter().map(|(_, t)| t.as_str()))
        .chain([e.sdk.as_str()])
''','''fn names_of(e: &EmittedWithSdk, jobs: usize) -> SignatureNames {
    let texts: Vec<&str> = (e.emitted.modules.iter().map(|(_, t)| t.as_str()))
        .chain([e.bootstrap.as_str(), e.sdk.as_str()])
'''),
('''        _ => None,
    };
    for round in 1..=max_rounds {
''','''        _ => None,
    };
    // The dynamic uses of the emissions so far, for which the classes write
    // stubs (`dartforge_emit_js::dynamic_uses`).
    let mut uses = dartforge_emit_js::dynamic_uses::Uses::new();
    for round in 1..=max_rounds {
'''),
('''            symbol_signatures: signatures.map(|s| &s.symbols),
''','''            symbol_signatures: signatures.map(|s| &s.symbols),
            dynamic_uses: Some(&uses),
'''),
('''                    .collect(),
                late_fields: k.late_fields,
            }),''','''                    .collect(),
                late_fields: k.late_fields,
                dynamic_uses: uses.clone(),
            }),'''),
('''                libraries: libraries.clone(),
                late_fields: false,
            }),''','''                libraries: libraries.clone(),
                late_fields: false,
                dynamic_uses: uses.clone(),
            }),'''),
('''        // The names this emission had no signature entries for.
        let grown = found.as_mut().is_some_and(|names| {
            let new = names_of(&e, jobs);
            let grown = !new.is_subset(names);
            names.extend(new);
            grown
        });
''','''        // The names this emission had no signature entries for, and the dynamic
        // uses it had no stubs for.
        let grown = found.as_mut().is_some_and(|names| {
            let new = names_of(&e, jobs);
            let grown = !new.is_subset(names);
            names.extend(new);
            grown
        });
        let grown = dartforge_emit_js::dynamic_uses::add(&mut uses, &e.dynamic_uses) || grown;
'''))
Q='emit_js_production/src/filter.rs'
sub(Q,('''    /// The short recipe ids ranked by the world (`recipe_ids`); `None`: the
    /// program's order.
''','''    /// The dynamic uses that get stubs (`dartforge_emit_js::dynamic_uses`).
    pub dynamic_uses: Option<&'m dartforge_emit_js::dynamic_uses::Uses>,
    /// The short recipe ids ranked by the world (`recipe_ids`); `None`: the
    /// program's order.
'''),
('''    fn recipe_ids(&self) -> Option<&[String]> {
        self.recipe_ids
    }
''','''    fn dynamic_uses(
        &self,
        name: &str,
    ) -> Option<&std::collections::BTreeSet<dartforge_emit_js::dynamic_uses::Use>> {
        self.dynamic_uses?.get(name)
    }
    fn recipe_ids(&self) -> Option<&[String]> {
        self.recipe_ids
    }
'''))
sub('emit_js_production/src/lib.rs',('''            symbol_signatures: None,
''','''            symbol_signatures: None,
            dynamic_uses: None,
'''))
s=f('emit_js_production/src/lib.rs'); i=s.index('dartforge_emit_js::Emitted {\n            modules'); j=s.index('            paths',i); k=s.index('\n',j)+1
print(s[j:k]); s=s[:k]+'            dynamic_uses: Default::default(),\n'+s[k:]; t['emit_js_production/src/lib.rs']=s
import sys
if len(sys.argv)>1:
    for p,s in t.items(): open(B+p,'w').write(s)
