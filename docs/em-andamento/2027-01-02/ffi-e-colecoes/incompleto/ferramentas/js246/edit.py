import re
T='/Volumes/DISK/MyRustProjects/dartforge/target/tmp-fuzz/base5/t246/'
def sub(f,a,b,n=1):
    p=T+f; t=open(p,encoding='utf-8').read(); assert t.count(a)==n,(f,t.count(a),a[:90]); open(p,'w',encoding='utf-8').write(t.replace(a,b))
B='crates/emit_js/src/body.rs'
sub(B,'''        // Production: a class whose subtypes are all its subclasses is
        // tested by the prototype chain, as `dart2js` does, without
        // evaluating its rti (`null instanceof C` is false, as `null is C`).
        // `DARTFORGE_JSPROD_INSTANCEOF=0` keeps the rti test.
        if let Ty::Iface {
            class,
            args,
            nullable: false,
        } = t
            && args.is_empty()
            && self.ctx.production()
            && self.ctx.nominal_class(*class)
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_INSTANCEOF")
                .is_none_or(|v| v != "0")
        {
            self.m.note_class(*class);
            let mut reference = self.class_ref(*class);
            if crate::module::unit_markers(self.ctx) {
                reference = crate::module::marked_class(*class, &reference);
            }
''','''        // Production: when one class is above every object of the type, the
        // prototype chain answers, as `dart2js` does, without evaluating the
        // rti (`null instanceof C` is false, as `null is C`).
        // `DARTFORGE_JSPROD_INSTANCEOF=0` keeps the rti test.
        if let Ty::Iface {
            class,
            args,
            nullable: false,
        } = t
            && self.ctx.production()
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_INSTANCEOF")
                .is_none_or(|v| v != "0")
            && let Some(class) = self.ctx.class_of_every_instance(*class, args, self.lib)
        {
            self.m.note_class(class);
            let mut reference = self.class_ref(class);
            // The libraries of the SDK are always loaded, and their text has no marks.
            if crate::module::unit_markers(self.ctx)
                && !self.ctx.libs[self.ctx.lib_of_class(class).0 as usize].is_sdk
            {
                reference = crate::module::marked_class(class, &reference);
            }
''')
sub(B,'''                return value.clone();
            }
        }
        Js::prim(format!("{}[_as]({})", self.rti(t), value.code))
    }
''','''                return value.clone();
            }
        }
        Js::prim(format!("{}({})", self.check_function(t), value.code))
    }

    /// The function that checks that a value is a `t`: `f` in `f(x)`. In production the
    /// types that have one of their own in `dart:_rti` call it, as dart2js does
    /// (`findAsCheck` of `js_backend/specialized_checks.dart`): through the object of the
    /// type a check reads two properties and calls two functions.
    /// `DARTFORGE_JSPROD_PRIMITIVE_CASTS=0` always goes through the object.
    pub(crate) fn check_function(&self, t: &Ty) -> String {
        if let Ty::Iface {
            class,
            args,
            nullable,
        } = t
            && self.ctx.production()
            && self.ctx.sdk.is_some()
            && args.iter().all(Ty::is_dynamic)
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_PRIMITIVE_CASTS")
                .is_none_or(|v| v != "0")
        {
            let named = [
                (self.ctx.int_, "Int"),
                (self.ctx.num_, "Num"),
                (self.ctx.double_, "Double"),
                (self.ctx.string_, "String"),
                (self.ctx.bool_, "Bool"),
                (self.ctx.list_, "List"),
            ];
            if let Some((_, name)) = named.iter().find(|(c, _)| *c == Some(*class)) {
                let or_null = if *nullable { "Q" } else { "" };
                return format!("dart_rti._as{name}{or_null}");
            }
        }
        format!("{}[_as]", self.rti(t))
    }
''')
sub('crates/emit_js/src/expr.rs','''        Js::prim(format!("{}[_as]({})", self.rti(result), js.code))
''','''        Js::prim(format!("{}({})", self.check_function(result), js.code))
''')
O='crates/emit_js/src/own_sdk.rs'
sub(O,'''                "{1}[_as]({0});\\n",
                l.js,
                e.rti(&e.ctx.ty_of(declared.ty))
''','''                "{1}({0});\\n",
                l.js,
                e.check_function(&e.ctx.ty_of(declared.ty))
''')
sub(O,'''                "if ({0} != null) {1}[_as]({0});\\n",
                l.js,
                e.rti(&l.ty)
''','''                "if ({0} != null) {1}({0});\\n",
                l.js,
                e.check_function(&l.ty)
''')
sub(O,'''            out.push_str(&format!("{1}[_as]({0});\\n", l.js, e.rti(&l.ty)));
''','''            out.push_str(&format!("{1}({0});\\n", l.js, e.check_function(&l.ty)));
''')
M='crates/emit_js/src/module.rs'
sub(M,'''                prologue.push_str(&format!("{}[_as]({});\\n", seen.rti(&ty), names[i].2));
''','''                let check = seen.check_function(&ty);
                prologue.push_str(&format!("{check}({});\\n", names[i].2));
''')
sub(M,'''        format!("{}[_as]", seen.rti(&ret))
''','''        seen.check_function(&ret)
''')
sub(M,'''                    "[{key}](v) {{ {}[_as](v); return this[{sym}] = v; }}",
                    e.rti(&f.ty)
''','''                    "[{key}](v) {{ {}(v); return this[{sym}] = v; }}",
                    e.check_function(&f.ty)
''')
sub(M,'''                format!("{}[_as](v); ", e.rti(&stub.ty))
''','''                format!("{}(v); ", e.check_function(&stub.ty))
''')
sub(M,'''                Some(e.rti(&f.ty))
            } else {
                None
            };
            if f.late {''','''                Some(e.check_function(&f.ty))
            } else {
                None
            };
            if f.late {''')
sub(M,'''                    .map(|r| format!("{r}[_as](v); "))
''','''                    .map(|check| format!("{check}(v); "))
''')
sub(M,'''"set {key}(value) {{ {check}[_as](value); this[{sym}] = value; }}"''','''"set {key}(value) {{ {check}(value); this[{sym}] = value; }}"''')
sub(M,'''format!("{}[_as](v); ", se.rti(&value))''','''format!("{}(v); ", se.check_function(&value))''',2)
sub(M,'''                        format!("{}[_as]", se.rti(&ret))
''','''                        se.check_function(&ret)
''')
sub(M,'''                "set {key}(v) {{ {}[_as](v); super{write} = v; }}",
                se.rti(&stub.ty)
''','''                "set {key}(v) {{ {}(v); super{write} = v; }}",
                se.check_function(&stub.ty)
''')
sub(M,'''                let rti = se.rti(&check.ty);
                match &check.param {''','''                let test = se.check_function(&check.ty);
                match &check.param {''')
sub(M,'''format!("{rti}[_as]({a}); ")''','''format!("{test}({a}); ")''')
sub(M,'''format!("if ({a} !== void 0) {rti}[_as]({a}); ")''','''format!("if ({a} !== void 0) {test}({a}); ")''')
sub(M,'''{o}{k} !== void 0) {rti}[_as]({o}{k}); "''','''{o}{k} !== void 0) {test}({o}{k}); "''')
sub(M,'''        let rti = e.rti(&ty);
        let at = first + i;''','''        let check = e.check_function(&ty);
        let at = first + i;''')
sub(M,'''format!("if ({passed}) {rti}[_as]({value}); ")''','''format!("if ({passed}) {check}({value}); ")''')
sub(M,'''format!("{rti}[_as]({passed} ? {value} : null); ")''','''format!("{check}({passed} ? {value} : null); ")''')
sub(M,'''format!("{rti}[_as](args[{at}]); ")''','''format!("{check}(args[{at}]); ")''')
C='crates/emit_js/src/ctx.rs'
sub(C,'''    pub fn nominal_class(&self, c: ClassId) -> bool {
''','''    pub fn nominal_class(&self, c: ClassId) -> bool {
''')
t=open(T+C,encoding='utf-8').read()
i=t.index('    pub fn nominal_class('); j=t.index('\n    }\n',i)+len('\n    }\n')
t=t[:j]+'''
    /// The class whose JavaScript `instanceof` is the test `is c<args>` written in
    /// `library`: the lowest one above (`extends`) every object that the program
    /// creates of type `c`, when it is a `c` itself. The answer of a class does not
    /// depend on its type arguments where `args` take any. dart2js:
    /// `findIsTestSpecialization` (`js_backend/specialized_checks.dart`).
    pub fn class_of_every_instance(
        &self,
        c: ClassId,
        args: &[Ty],
        library: LibraryId,
    ) -> Option<ClassId> {
        if args.is_empty() && self.nominal_class(c) {
            return Some(c);
        }
        // The private libraries of the runtime run while it loads, and the class may
        // not be there yet.
        if !args.iter().all(|a| crate::own_sdk::is_top(self, a))
            || self.program.class(c).kind == ClassKind::ExtensionType
            || self.program.library(library).uri.starts_with("dart:_")
        {
            return None;
        }
        let mut common: Option<Vec<ClassId>> = None;
        for k in self.filter?.created_below(c)? {
            let above = self.superclasses_of_dart(k)?;
            match &mut common {
                Some(common) => common.retain(|s| above.contains(s)),
                None => common = Some(above),
            }
        }
        // A library of the SDK loads before the program, and does not name its classes.
        let is_sdk = |library: LibraryId| self.libs[library.0 as usize].is_sdk;
        common?.into_iter().find(|&s| {
            Some(s) != self.object
                && (!is_sdk(library) || is_sdk(self.lib_of_class(s)))
                && self.is_subclass(s, c)
        })
    }

    /// `c` and the classes above it, when the chain of prototypes of its objects has
    /// them all: none is a class of JavaScript or of the browser.
    fn superclasses_of_dart(&self, c: ClassId) -> Option<Vec<ClassId>> {
        let mut out = Vec::new();
        let mut at = Some(c);
        while let Some(k) = at.filter(|k| !out.contains(k)) {
            if self.native_set.contains(&k)
                || self.js_classes.contains_key(&k)
                || self.program.library(self.lib_of_class(k)).uri == "dart:_interceptors"
            {
                return None;
            }
            out.push(k);
            at = self.superclass_of(k);
        }
        Some(out)
    }
'''+t[j:]
open(T+C,'w',encoding='utf-8').write(t)
sub('crates/emit_js/src/filter.rs','''    /// Whether the program can have a value that the scripts of the page choose,
''','''    /// The classes of the objects that the program creates below `c`, when the closed
    /// world lists them all. Without a filter, never.
    fn created_below(&self, _c: ClassId) -> Option<Vec<ClassId>> {
        None
    }
    /// Whether the program can have a value that the scripts of the page choose,
''')
F='crates/emit_js_production/src/filter.rs'
sub(F,'''    fn instances_all(&self, c: ClassId, test: impl Fn(ClassId) -> bool) -> bool {
        let class = self.program.class(c);
        if Some(class.library) == self.program.core
            && matches!(
                self.interner.resolve(class.name),
                "Object" | "Function" | "Record"
            )
        {
            return false;
        }
''','''    fn instances_all(&self, c: ClassId, test: impl Fn(ClassId) -> bool) -> bool {
        if !self.lists_instances(c) {
            return false;
        }
''')
sub(F,'''                .all(|&k| test(k) || self.without_own_instances(k))
    }
''','''                .all(|&k| test(k) || self.without_own_instances(k))
    }

    /// Whether the objects below `c` all have a class in the world's list.
    fn lists_instances(&self, c: ClassId) -> bool {
        let class = self.program.class(c);
        Some(class.library) != self.program.core
            || !matches!(
                self.interner.resolve(class.name),
                "Object" | "Function" | "Record"
            )
    }
''')
sub(F,'''    fn host_values(&self) -> bool {
''','''    fn created_below(&self, c: ClassId) -> Option<Vec<ClassId>> {
        self.lists_instances(c).then(|| {
            (self.world.instantiated_subtypes(c).iter().copied())
                .filter(|&k| !self.without_own_instances(k))
                .collect()
        })
    }
    fn host_values(&self) -> bool {
''')
S='crates/emit_js/src/sdk_patches.rs'
sub(S,'''    // `_children` is this text, whose class its annotation already says.
''','''    // The test of a type with arguments (`x is Map<String, dynamic>`) asked for the type
    // of an object of Dart through two functions that ask again what the object is. The
    // first looks for functions only, which are no objects of Dart.
    (
        Some("DARTFORGE_JSPROD_TYPE_OF_OBJECTS"),
        "_internal/js_shared/lib/rti.dart",
        "  Rti objectRti = instanceOrFunctionType(object, testRti);\\n",
        r##"  Rti objectRti;
  if (_isDartObject(object)) {
    objectRti = _instanceType(object);
  } else if (!JS_GET_FLAG('HOST_VALUES') && _Utils.isArray(object)) {
    objectRti = _arrayInstanceType(object);
  } else {
    objectRti = instanceOrFunctionType(object, testRti);
  }
"##,
    ),
    // `as List`: an array is one, and its type says nothing more. The emitter calls the
    // function (`FnEmitter::check_function`), as those of `int` and `String`.
    (
        Some("DARTFORGE_JSPROD_PRIMITIVE_CASTS"),
        "_internal/js_shared/lib/rti.dart",
        "/// Specialization for 'as int'.\\n",
        r##"bool _isArrayOfDart(Object? object) {
  if (!_Utils.isArray(object)) return false;
  if (!JS_GET_FLAG('HOST_VALUES')) return true;
  // An array of another window gets its class in the general test.
  try {
    return JS<bool>('!', '# instanceof Array', object);
  } catch (_) {
    return false;
  }
}

/// Specialization for 'as List'.
Object? _asList(Object? object) {
  if (_isArrayOfDart(object)) return object;
  return Rti._asCheck(TYPE_REF<List<dynamic>>(), object);
}

/// Specialization for 'as List?'.
Object? _asListQ(Object? object) {
  if (object == null || _isArrayOfDart(object)) return object;
  return Rti._asCheck(TYPE_REF<List<dynamic>?>(), object);
}

/// Specialization for 'as int'.
"##,
    ),
    // The body of `List.castFrom`, which made the type of the new list twice.
    (
        Some("DARTFORGE_JSPROD_PRIMITIVE_CASTS"),
        "_internal/js_dev_runtime/private/js_array.dart",
        "  List<R> cast<R>() => List.castFrom<E, R>(this);\\n",
        "  List<R> cast<R>() => CastList<E, R>(this);\\n",
    ),
    // `_children` is this text, whose class its annotation already says.
''')
