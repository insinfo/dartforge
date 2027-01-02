import re
R='w/crates/frontend/src/parser/'
class F:
    def __init__(s,p): s.p=R+p if not p.startswith('w/') else p; s.t=open(s.p).read()
    def put(s,a,b,n=1):
        assert s.t.count(a)==n,(s.p,s.t.count(a),a[:90]); s.t=s.t.replace(a,b); return s
    def save(s): open(s.p,'w').write(s.t)
e=F('expressions.rs')
e.put('''        if let Some((op, len)) = self.assignment_op_here() {
            for _ in 0..len {
                self.advance();
            }
''','''        if let Some((op, len)) = self.assignment_op_here() {
            self.advance_operator(len);
''',2)
e.put('''            if self.eat_kw(Keyword::Case) {
                case_pattern =''','''            if self.at_kw(Keyword::Case) {
                let case_ = self.advance().span;
                self.require(Feature::Patterns, case_);
                case_pattern =''')
e.save()
s=F('statements.rs')
s.put('''        if self.eat_kw(Keyword::Case) {
            case_pattern = Some''','''        if self.at_kw(Keyword::Case) {
            let case_ = self.advance().span;
            self.require(Feature::Patterns, case_);
            case_pattern = Some''')
s.put('''                // Before 3.0 (`allowPatterns` false), `case` takes an expression
                // (`parseSwitchCase`: `parseExpression`).
                let pattern =
                    if self.features.version() < crate::features::LanguageVersion::new(3, 0) {
                        let start_offset = self.span();
                        let e = self.parse_expression()?;
                        self.push_pattern(start_offset, crate::ast::PatternKind::Constant(e))
                    } else {
                        self.parse_pattern_in(super::patterns::PatternContext::Matching)?
                    };
                let guard = if self.eat_ident("when") {''','''                // Before 3.0 (`allowPatterns` false), `case` takes an expression
                // (`parseSwitchCase`: `parseExpression`), and no `when` comes after it.
                let patterns = self.features.has(Feature::Patterns);
                let pattern = if patterns {
                    self.parse_pattern_in(super::patterns::PatternContext::Matching)?
                } else {
                    let start_offset = self.span();
                    let e = self.parse_expression()?;
                    self.push_pattern(start_offset, crate::ast::PatternKind::Constant(e))
                };
                let guard = if patterns && self.eat_ident("when") {''')
s.save()
