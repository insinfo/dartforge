//! `--legacy-browsers`: the library functions newer than ES2017 that a file
//! cites, defined when the browser lacks them, and the two older ones that a
//! covered browser gets wrong (`Math.round`, `String.prototype.trim`).
//!
//! Only what the file cites is written ([`Cited`], read from the tree before
//! the property renaming, which also mints `at` as a short name). A property
//! that only Dart objects have (`properties::Names::is_only_of_dart`) is not a
//! citation; an equal *string* of the program (`callMethod('at'.toJS, …)`)
//! is: it costs bytes and never changes behavior.
//!
//! Every function follows the algorithm of ECMA-262, is not enumerable and
//! is defined only when missing; `Math.round` and `trim` are tested once, at
//! the start, and replaced only by a browser that fails the test:
//!
//! * Safari before 12 rounds `0.49999999999999994` to 1;
//! * Safari before 12 trims U+180E, a space only until Unicode 6.2.
//!
//! `BigInt` and `structuredClone` have no faithful definition in JavaScript
//! and stay out (`docs/JS-PRODUCAO.md`, old browsers).

use std::collections::BTreeSet;

/// The names looked for. `round` stands for `Math.round`.
const NAMES: &[&str] = &[
    "asyncIterator",
    "at",
    "finally",
    "flat",
    "flatMap",
    "fromEntries",
    "queueMicrotask",
    "round",
    "trim",
    "trimEnd",
    "trimStart",
];

/// The names of [`NAMES`] that a file cites.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cited {
    /// As a *string* or a free identifier: never renamed.
    fixed: BTreeSet<&'static str>,
    /// As a property.
    members: BTreeSet<&'static str>,
}

/// The name in [`NAMES`] equal to `n`.
fn known(n: &str) -> Option<&'static str> {
    NAMES.iter().find(|x| **x == n).copied()
}

/// Whether the expression is the global `Math`.
fn is_math(e: &oxc_ast::ast::Expression<'_>) -> bool {
    matches!(e, oxc_ast::ast::Expression::Identifier(i) if i.name == "Math")
}

/// Whether the expression is `x.Math`: the global one, or a class of the
/// program.
fn is_a_math(e: &oxc_ast::ast::Expression<'_>) -> bool {
    matches!(e, oxc_ast::ast::Expression::StaticMemberExpression(m) if m.property.name == "Math")
}

/// Whether the call is `dart.recordLiteral(shape, count, names, values)`, also
/// flattened (`flatten.rs`).
fn is_record_literal(e: &oxc_ast::ast::CallExpression<'_>) -> bool {
    use oxc_ast::ast::Expression;
    match &e.callee {
        Expression::StaticMemberExpression(m) => {
            m.property.name == "recordLiteral"
                && matches!(&m.object, Expression::Identifier(i) if i.name == "dart")
        }
        Expression::Identifier(i) => {
            crate::flatten::member(i.name.as_str(), "dart") == Some("recordLiteral")
        }
        _ => false,
    }
}

/// Whether the variable is one that `minify::dedup_strings` declares.
fn is_shared_string(n: &str) -> bool {
    n.strip_prefix("t$S")
        .is_some_and(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
}

impl Cited {
    /// Reads the *strings* of the tree. Done before compression, which joins
    /// lists of *strings* in one. The names of the fields of a record are not
    /// *strings* of the program; a *string* that the file declares once
    /// (`minify::dedup_strings`) counts where the variable is read.
    pub fn read_strings(&mut self, program: &oxc_ast::ast::Program<'_>) {
        use oxc_ast_visit::{Visit, walk};
        struct Strings<'c> {
            cited: &'c mut Cited,
            math: bool,
            shared: std::collections::HashMap<String, String>,
        }
        impl Strings<'_> {
            fn cite(&mut self, v: &str) {
                self.math |= v == "Math";
                self.cited.fixed.extend(known(v));
            }
        }
        impl<'a> Visit<'a> for Strings<'_> {
            fn visit_string_literal(&mut self, it: &oxc_ast::ast::StringLiteral<'a>) {
                if let Some(v) = it.value.as_str() {
                    self.cite(v);
                }
            }
            fn visit_variable_declarator(&mut self, it: &oxc_ast::ast::VariableDeclarator<'a>) {
                use oxc_ast::ast::{BindingPattern, Expression};
                if let (BindingPattern::BindingIdentifier(i), Some(Expression::StringLiteral(s))) =
                    (&it.id, &it.init)
                    && is_shared_string(i.name.as_str())
                    && let Some(v) = s.value.as_str()
                {
                    self.shared.insert(i.name.to_string(), v.to_string());
                } else {
                    walk::walk_variable_declarator(self, it);
                }
            }
            fn visit_identifier_reference(&mut self, it: &oxc_ast::ast::IdentifierReference<'a>) {
                if let Some(v) = self.shared.get(it.name.as_str()).cloned() {
                    self.cite(&v);
                }
            }
            fn visit_call_expression(&mut self, it: &oxc_ast::ast::CallExpression<'a>) {
                if is_record_literal(it) {
                    it.arguments
                        .iter()
                        .skip(3)
                        .for_each(|x| self.visit_argument(x));
                } else {
                    walk::walk_call_expression(self, it);
                }
            }
        }
        let had_round = self.fixed.contains("round");
        let mut v = Strings {
            cited: self,
            math: false,
            shared: std::collections::HashMap::new(),
        };
        v.visit_program(program);
        // A `"round"` alone is the name of Dart's method.
        if !v.math && !had_round {
            self.fixed.remove("round");
        }
    }

    /// Reads the properties and the free identifiers of the tree.
    pub fn read_members(&mut self, program: &oxc_ast::ast::Program<'_>) {
        use oxc_ast::ast::PropertyKey;
        use oxc_ast_visit::{Visit, walk};
        struct Members<'c>(&'c mut Cited);
        impl Members<'_> {
            fn member(&mut self, n: &str) {
                if n != "round" {
                    self.0.members.extend(known(n));
                }
            }
        }
        impl<'a> Visit<'a> for Members<'_> {
            fn visit_static_member_expression(
                &mut self,
                it: &oxc_ast::ast::StaticMemberExpression<'a>,
            ) {
                if it.property.name == "round" && is_math(&it.object) {
                    self.0.fixed.insert("round");
                }
                if it.property.name == "round" && is_a_math(&it.object) {
                    self.0.members.insert("round");
                }
                self.member(it.property.name.as_str());
                walk::walk_static_member_expression(self, it);
            }
            fn visit_identifier_reference(&mut self, it: &oxc_ast::ast::IdentifierReference<'a>) {
                if it.name == "queueMicrotask" {
                    self.0.fixed.insert("queueMicrotask");
                }
            }
            fn visit_binding_property(&mut self, it: &oxc_ast::ast::BindingProperty<'a>) {
                if let PropertyKey::StaticIdentifier(k) = &it.key {
                    if k.name == "round" {
                        self.0.members.insert("round");
                    }
                    self.member(k.name.as_str());
                }
                walk::walk_binding_property(self, it);
            }
        }
        Members(self).visit_program(program);
    }

    /// Forgets the properties that are only of Dart objects.
    pub fn drop_members(&mut self, only_of_dart: impl Fn(&str) -> bool) {
        self.members.retain(|n| !only_of_dart(n));
    }

    /// Reads a file that is not going to be renamed.
    ///
    /// # Errors
    ///
    /// The text is not valid JS for the parser.
    pub fn of_text(js: &str) -> Result<Cited, String> {
        let allocator = oxc_allocator::Allocator::default();
        let parsed = oxc_parser::Parser::new(&allocator, js, oxc_span::SourceType::cjs()).parse();
        if let Some(e) = parsed.diagnostics.first() {
            return Err(format!("oxc could not parse the production file: {e}"));
        }
        let mut c = Cited::default();
        c.read_strings(&parsed.program);
        c.read_members(&parsed.program);
        Ok(c)
    }

    /// Every name, for a file that could not be read.
    pub fn everything() -> Cited {
        Cited {
            fixed: NAMES.iter().copied().collect(),
            members: BTreeSet::new(),
        }
    }

    fn has(&self, n: &str) -> bool {
        self.fixed.contains(n) || self.members.contains(n)
    }

    /// The statement that defines what the file cites; empty when it cites
    /// nothing. It goes after `bundle::DEFINE_GLOBAL_THIS`.
    pub fn prelude(&self) -> String {
        let any = |ns: &[&str]| ns.iter().any(|n| self.has(n));
        let mut out = String::new();
        // Each helper only with a user, in dependency order.
        if any(&["at", "flat", "flatMap", "trim", "trimEnd", "trimStart"]) {
            out.push_str(TO_OBJECT);
        }
        if any(&["at", "flat", "flatMap"]) {
            out.push_str(TO_LENGTH);
        }
        if any(&["at", "trim", "trimEnd", "trimStart"]) {
            out.push_str(TO_STRING);
        }
        if any(&["trim", "trimEnd", "trimStart"]) {
            out.push_str(TRIM);
        }
        if any(&["flat", "flatMap"]) {
            out.push_str(FLATTEN);
        }
        for (n, text) in DEFINITIONS {
            if self.has(n) {
                out.push_str(text);
            }
        }
        if out.is_empty() {
            return out;
        }
        format!("(function(){{\"use strict\";{DEFINE}{out}}})();\n")
    }
}

/// `d(o, {n(){…}}, force)`: the methods `o` lacks (all of them with `force`).
const DEFINE: &str = "function d(o,m,f){for(var n in m)!f&&n in o||Object.defineProperty(o,n,{value:m[n],writable:!0,configurable:!0})}";

/// `ToObject`.
const TO_OBJECT: &str = "function o(v){if(v==null)throw new TypeError(\"Cannot convert undefined or null to object\");return Object(v)}";

/// `LengthOfArrayLike`.
const TO_LENGTH: &str =
    "function l(v){return Math.min(Math.max(Math.trunc(v.length)||0,0),9007199254740991)}";

/// `RequireObjectCoercible` and `ToString` (a template refuses a symbol).
const TO_STRING: &str = "function s(v){o(v);return`${v}`}";

/// `TrimString`: `WhiteSpace` and `LineTerminator`, one unit at a time from
/// each side (`/[…]+$/` is quadratic in runs of spaces that are not final).
const TRIM: &str = r#"var w=/[\t-\r \xa0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000\ufeff]/;function t(v,a,b){v=s(v);var i=0,j=v.length;if(a)while(i<j&&w.test(v[i]))i++;if(b)while(i<j&&w.test(v[j-1]))j--;return v.slice(i,j)}"#;

/// `ArraySpeciesCreate(v, 0)` and `FlattenIntoArray`, which returns the next
/// index of the target.
const FLATTEN: &str = "function c(v){if(!Array.isArray(v))return[];var k=v.constructor;if(Object(k)===k){k=k[Symbol.species];if(k===null)k=void 0}return k===void 0?[]:new k(0)}function p(r,v,n,j,e,f,a){for(var i=0;i<n;i++)if(i in v){var x=v[i];if(f)x=f.call(a,x,i,v);if(e>0&&Array.isArray(x))j=p(r,x,l(x),j,e-1);else{if(j>=9007199254740991)throw new TypeError(\"Invalid array length\");Object.defineProperty(r,j++,{value:x,writable:!0,enumerable:!0,configurable:!0})}}return j}";

/// The definition of each name.
const DEFINITIONS: &[(&str, &str)] = &[
    (
        "asyncIterator",
        "Symbol.asyncIterator||Object.defineProperty(Symbol,\"asyncIterator\",{value:Symbol(\"Symbol.asyncIterator\")});",
    ),
    (
        "at",
        "function a(v,n,i){i=Math.trunc(i)||0;if(i<0)i+=n;return i<0||i>=n?void 0:v[i]}d(Array.prototype,{at(i){var v=o(this);return a(v,l(v),i)}});d(String.prototype,{at(i){var v=s(this);return a(v,v.length,i)}});var y=Object.getPrototypeOf(Int8Array.prototype),g=Object.getOwnPropertyDescriptor(y,\"length\").get;d(y,{at(i){return a(this,g.call(this),i)}});",
    ),
    (
        "finally",
        "d(Promise.prototype,{finally(f){if(Object(this)!==this)throw new TypeError(\"Promise.prototype.finally called on a non-object\");var k=this.constructor;if(k===void 0)k=Promise;else{if(Object(k)!==k)throw new TypeError(\"The constructor is not an object\");k=k[Symbol.species];if(k==null)k=Promise}function q(){return Promise.resolve.call(k,f())}return typeof f==\"function\"?this.then(function(v){return q().then(function(){return v})},function(e){return q().then(function(){throw e})}):this.then(f,f)}});",
    ),
    (
        "flat",
        "d(Array.prototype,{flat(){var v=o(this),n=l(v),e=arguments[0],r;e=e===void 0?1:Math.trunc(e)||0;r=c(v);p(r,v,n,0,e);return r}});",
    ),
    (
        "flatMap",
        "d(Array.prototype,{flatMap(f){var v=o(this),n=l(v),r;if(typeof f!=\"function\")throw new TypeError(\"flatMap needs a function\");r=c(v);p(r,v,n,0,1,f,arguments[1]);return r}});",
    ),
    // A repeated key is assigned: Safari 11 moves a redefined property to the
    // end.
    (
        "fromEntries",
        "d(Object,{fromEntries(v){if(v==null)throw new TypeError(\"Cannot convert undefined or null to object\");var r={};for(var e of v){if(Object(e)!==e)throw new TypeError(\"An iterator value is not an entry object\");var k=e[0],x=e[1];k=Reflect.ownKeys({[k]:0})[0];if(r.hasOwnProperty.call(r,k))r[k]=x;else Object.defineProperty(r,k,{value:x,writable:!0,enumerable:!0,configurable:!0})}return r}});",
    ),
    // An error thrown by the callback is reported, as a task of its own.
    (
        "queueMicrotask",
        "d(globalThis,{queueMicrotask(f){if(typeof f!=\"function\")throw new TypeError(\"queueMicrotask needs a function\");Promise.resolve().then(function(){try{f()}catch(e){setTimeout(function(){throw e})}})}});",
    ),
    // `x - floor(x)` is exact, or rounds without crossing 0.5; the result
    // between -0.5 and 0 is -0.
    (
        "round",
        "d(Math,{round(x){var f=Math.floor(x=+x),r=x-f<.5?f:f+1;return r||x>=0||x!=x?r:-0}},Math.round(.49999999999999994));",
    ),
    (
        "trim",
        "d(String.prototype,{trim(){return t(this,1,1)}},!\"\\u180e\".trim());",
    ),
    (
        "trimEnd",
        "d(String.prototype,{trimEnd(){return t(this,0,1)}});",
    ),
    (
        "trimStart",
        "d(String.prototype,{trimStart(){return t(this,1,0)}});",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn cited(js: &str) -> Vec<&'static str> {
        let c = Cited::of_text(js).unwrap();
        NAMES.iter().copied().filter(|n| c.has(n)).collect()
    }

    #[test]
    fn reads_members_strings_and_free_names() {
        assert_eq!(cited("x.trimEnd(); y.toString()"), ["trimEnd"]);
        assert_eq!(cited("call(o, 'at', 1)"), ["at"]);
        assert_eq!(cited("queueMicrotask(f)"), ["queueMicrotask"]);
        assert_eq!(cited("var {fromEntries: f} = Object"), ["fromEntries"]);
    }

    #[test]
    fn round_is_only_the_one_of_math() {
        assert!(cited("x.round(); f('round')").is_empty());
        assert_eq!(cited("Math.round(x)"), ["round"]);
        assert_eq!(cited("self.Math.round(x)"), ["round"]);
        assert_eq!(cited("call(get('Math'), 'round', x)"), ["round"]);
    }

    #[test]
    fn a_member_of_dart_is_not_a_citation() {
        let mut c = Cited::of_text("x.at(1); x.flat(); call(o, 'flat')").unwrap();
        c.drop_members(|n| n == "at" || n == "flat");
        assert!(!c.has("at"));
        assert!(c.has("flat"));
    }

    #[test]
    fn the_names_of_the_fields_of_a_record_are_not_citations() {
        let record = r#"dart.recordLiteral("2;at,flat", 0, ["at", "flat"], [1, X])"#;
        assert!(cited(&record.replace('X', "2")).is_empty());
        assert_eq!(cited(&record.replace('X', "call(o, 'at')")), ["at"]);
        assert_eq!(cited(&record.replace("dart.", "x.")), ["at", "flat"]);
        assert!(cited(&record.replace("dart.", "dart$$").replace('X', "2")).is_empty());
    }

    #[test]
    fn a_shared_string_is_cited_where_it_is_read() {
        let record =
            r#"var t$S0 = "flat", t$S1 = "at"; dart$$recordLiteral("1;flat", 0, [t$S0], [X])"#;
        assert!(cited(&record.replace('X', "2")).is_empty());
        assert_eq!(cited(&record.replace('X', "call(o, t$S0)")), ["flat"]);
        assert_eq!(
            cited(r#"var t$S0 = "Math"; call(get(t$S0), "round", x)"#),
            ["round"]
        );
        assert_eq!(cited(r#"var x = "flat";"#), ["flat"]);
    }

    #[test]
    fn writes_nothing_when_nothing_is_cited() {
        assert_eq!(Cited::of_text("x.y()").unwrap().prelude(), "");
    }

    /// Every subset of one name and the whole set parse: no helper is
    /// missing from the source order.
    #[test]
    fn every_prelude_parses() {
        for n in NAMES {
            let c = Cited {
                fixed: [*n].into(),
                members: BTreeSet::new(),
            };
            Cited::of_text(&c.prelude()).unwrap();
        }
        Cited::of_text(&Cited::everything().prelude()).unwrap();
    }
}
