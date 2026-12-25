//! `--legacy-browsers`: the regular expressions that an old browser refuses.
//!
//! `JSSyntaxRegExp.makeNative` gives each expression to the `RegExp` of the
//! browser. When it refuses one (a lookbehind before Safari 16.4), the
//! option's patch of the SDK (`dartforge_emit_js::sdk_patches`) tries
//! `dartforgeRegExp`, the engine of `regexp_engine.js`; what it refuses too
//! throws the browser's `FormatException`. An expression that the browser
//! takes never reaches the engine.
//!
//! The engine is in the file only when some expression may need it
//! ([`needs_engine`]): without it the patch finds no `dartforgeRegExp` and
//! ends in the same `FormatException`.

use oxc_ast::ast::{Argument, Expression, ObjectPropertyKind, PropertyKey};
use oxc_ast_visit::{Visit, walk};

/// The engine, readable.
pub const SOURCE: &str = include_str!("regexp_engine.js");

/// The engine as it goes to the file: one statement that declares
/// `dartforgeRegExp`.
pub fn engine() -> &'static str {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TEXT.get_or_init(|| shorten().unwrap_or_else(|_| SOURCE.to_string()))
}

fn shorten() -> Result<String, String> {
    use oxc_minifier::{
        CompressOptions, MangleOptions, ManglePropertiesOptions, Minifier, MinifierOptions,
    };
    let allocator = oxc_allocator::Allocator::default();
    // A script: its declaration is global. In a CommonJS module it would be a
    // local that nothing reads, and the minifier would keep only the call.
    let kind = oxc_span::SourceType::script();
    let parsed = oxc_parser::Parser::new(&allocator, SOURCE, kind).parse();
    if let Some(e) = parsed.diagnostics.first() {
        return Err(e.to_string());
    }
    let mut program = parsed.program;
    let mut compress = CompressOptions::smallest();
    compress.max_iterations = Some(11);
    compress.target = oxc_compat::EngineTargets::from_target("es2017")?;
    let minified = Minifier::new(MinifierOptions {
        mangle: Some(MangleOptions::default()),
        // The engine's own properties, `_type`, `_program`…
        mangle_properties: Some(ManglePropertiesOptions::from_pattern("^_[a-z]")?),
        compress: Some(compress),
    })
    .minify(&allocator, &mut program);
    let mut text = oxc_codegen::Codegen::new()
        .with_options(oxc_codegen::CodegenOptions::minify())
        .with_scoping(minified.scoping)
        .with_private_member_mappings(minified.class_private_mappings)
        .build(&program)
        .code;
    text.push('\n');
    Ok(text)
}

/// Whether a file, with the names the emitter gives, creates an expression
/// that some browser of the option may refuse: one that is not a constant,
/// or a constant with syntax newer than ES2017 (lookbehind, named groups,
/// modifiers, `\p{…}`) or `dotAll`.
pub fn needs_engine(js: &str) -> bool {
    if !js.contains("RegExp") {
        return false;
    }
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, js, oxc_span::SourceType::cjs()).parse();
    if !parsed.diagnostics.is_empty() {
        return true;
    }
    let mut v = Creations(false);
    v.visit_program(&parsed.program);
    v.0
}

struct Creations(bool);

/// `core.RegExp` or `_js_helper.JSSyntaxRegExp`, not a class of the program
/// with one of the names (`L$main.RegExp`).
fn is_class(e: &Expression<'_>) -> bool {
    matches!(e, Expression::StaticMemberExpression(m) if is_class_member(m))
}

fn is_class_member(m: &oxc_ast::ast::StaticMemberExpression<'_>) -> bool {
    (m.property.name == "RegExp" || m.property.name == "JSSyntaxRegExp")
        && !matches!(&m.object, Expression::Identifier(i) if i.name.starts_with("L$"))
}

/// The constructor of one of the two classes: `core.RegExp.new`.
fn is_constructor(e: &Expression<'_>) -> bool {
    matches!(e, Expression::StaticMemberExpression(m)
        if m.property.name == "new" && is_class(&m.object))
}

/// The value of a constant expression with *strings* only.
fn constant(e: &Expression<'_>) -> Option<String> {
    match e {
        Expression::StringLiteral(l) => l.value.as_str().map(str::to_string),
        Expression::TemplateLiteral(t) if t.expressions.is_empty() => {
            t.quasis.first()?.value.cooked?.as_str().map(str::to_string)
        }
        Expression::ParenthesizedExpression(p) => constant(&p.expression),
        Expression::BinaryExpression(b)
            if b.operator == oxc_syntax::operator::BinaryOperator::Addition =>
        {
            Some(constant(&b.left)? + &constant(&b.right)?)
        }
        _ => None,
    }
}

/// Whether the pattern has syntax newer than ES2017. An escaped `\(?<` also
/// counts, which only costs bytes.
fn is_newer(pattern: &str) -> bool {
    let b = pattern.as_bytes();
    (0..b.len()).any(|i| match b[i] {
        b'(' => b.get(i + 1) == Some(&b'?') && !matches!(b.get(i + 2), Some(b':' | b'=' | b'!')),
        b'\\' => matches!(b.get(i + 1), Some(b'p' | b'P')),
        _ => false,
    })
}

fn may_be_refused(arguments: &[Argument<'_>]) -> bool {
    let constant_pattern = arguments
        .first()
        .and_then(Argument::as_expression)
        .and_then(constant);
    if constant_pattern.is_none_or(|p| is_newer(&p)) {
        return true;
    }
    match arguments.get(1).and_then(Argument::as_expression) {
        None => arguments.len() > 1,
        Some(Expression::ObjectExpression(o)) => o.properties.iter().any(|p| match p {
            ObjectPropertyKind::ObjectProperty(p) => match &p.key {
                PropertyKey::StaticIdentifier(k) => {
                    k.name == "dotAll"
                        && !matches!(&p.value, Expression::BooleanLiteral(b) if !b.value)
                }
                _ => true,
            },
            ObjectPropertyKind::SpreadProperty(_) => true,
        }),
        Some(_) => true,
    }
}

impl<'a> Visit<'a> for Creations {
    fn visit_assignment_expression(&mut self, it: &oxc_ast::ast::AssignmentExpression<'a>) {
        // The class `core.RegExp` itself, whose factory and tear-off pass
        // their arguments on, and the constructor it calls.
        if let oxc_ast::ast::AssignmentTarget::StaticMemberExpression(m) = &it.left
            && (m.property.name == "RegExp" && is_class_member(m)
                || m.property.name == "new" && is_class(&m.object))
        {
            return;
        }
        walk::walk_assignment_expression(self, it);
    }
    fn visit_call_expression(&mut self, it: &oxc_ast::ast::CallExpression<'a>) {
        if is_constructor(&it.callee) {
            self.0 |= may_be_refused(&it.arguments);
            self.visit_arguments(&it.arguments);
        } else {
            walk::walk_call_expression(self, it);
        }
    }
    fn visit_new_expression(&mut self, it: &oxc_ast::ast::NewExpression<'a>) {
        if is_constructor(&it.callee) {
            self.0 |= may_be_refused(&it.arguments);
            self.visit_arguments(&it.arguments);
        } else {
            walk::walk_new_expression(self, it);
        }
    }
    // Any other use of the constructor: a tear-off.
    fn visit_static_member_expression(&mut self, it: &oxc_ast::ast::StaticMemberExpression<'a>) {
        self.0 |= it.property.name == "new" && is_class(&it.object);
        walk::walk_static_member_expression(self, it);
    }
    fn visit_computed_member_expression(
        &mut self,
        it: &oxc_ast::ast::ComputedMemberExpression<'a>,
    ) {
        self.0 |= is_class(&it.object);
        walk::walk_computed_member_expression(self, it);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_without_newer_syntax_need_nothing() {
        for js in [
            "core.RegExp = class RegExp$ { static new(s, o) { return new h.JSSyntaxRegExp.new(s, {dotAll: o}); } static [\"_#new#tearOff\"](...a) { return core.RegExp.new(...a); } };",
            "(h.JSSyntaxRegExp.new = function(s, o) { h.JSSyntaxRegExp.makeNative(s); }).prototype = h.JSSyntaxRegExp.prototype;",
            "core.RegExp.new('^' + \"\\\\d+\" + '$', {multiLine: x, dotAll: false})",
            "f(core.RegExp.new(`(?:a)(?=b)(?!c)`), core.RegExp)",
            "L$main.RegExp = class RegExp$ {}; new L$main.RegExp.new(s)",
        ] {
            assert!(!needs_engine(js), "{js}");
        }
    }

    #[test]
    fn the_others_need_the_engine() {
        for js in [
            "core.RegExp.new(s)",
            "core.RegExp.new('a' + s)",
            "core.RegExp.new('(?<=a)b')",
            "core.RegExp.new('(?<!a)b')",
            "core.RegExp.new('(?<n>a)')",
            "core.RegExp.new('(?i:a)')",
            "core.RegExp.new('\\\\p{L}', {unicode: true})",
            "core.RegExp.new('.', {dotAll: true})",
            "core.RegExp.new('.', o)",
            "f(core.RegExp.new)",
            "f(core.RegExp[\"_#new#tearOff\"])",
            "new h.JSSyntaxRegExp.new(s)",
            "L$main.RegExp = class RegExp$ { m(s) { return core.RegExp.new(s); } }",
        ] {
            assert!(needs_engine(js), "{js}");
        }
    }

    #[test]
    fn the_engine_keeps_the_name_that_the_sdk_calls() {
        assert!(engine().starts_with("var dartforgeRegExp="));
        assert!(SOURCE.contains("\nvar dartforgeRegExp = "));
    }

    #[test]
    fn the_engine_is_shortened() {
        let text = shorten().unwrap();
        assert!(text.len() < 11_000, "{}", text.len());
        assert!(!text.contains("._program"));
    }
}
