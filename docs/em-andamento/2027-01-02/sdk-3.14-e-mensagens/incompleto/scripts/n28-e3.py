exec(open('e1.py').read().split("e=F('expressions.rs')")[0])
s=F('w/crates/analysis/src/simple_bounds.rs')
vis='''        let all = lists(a);
        // The type parameters in scope at a position: those of the lists
        // whose owner contains it.
        let visible = |pos: usize, name: SymbolId| {
            all.iter().any(|l| {
                l.scope.start <= pos
                    && pos <= l.scope.end
                    && l.params.iter().any(|p| p.name.sym == name)
            })
        };
'''
s.put(vis,'')
s.put('''        let a = &program.unit(u).ast;
        if without_generic_metadata {
''','''        let a = &program.unit(u).ast;
'''+vis+'''        // A name of a type parameter is not the alias that it hides.
        let parameter = |t: ast::TypeId| match &a.ty(t).kind {
            TypeKind::Named { name, .. } if name.len() == 1 => {
                visible(name[0].span.start, name[0].sym)
            }
            _ => false,
        };
        let refused = |t: ast::TypeId| {
            without_generic_metadata && !parameter(t) && generic_function(program, u, a, t, 0)
        };
        if without_generic_metadata {
''')
s.put('''                    if generic_function(program, u, a, x, 0) {
''','''                    if refused(x) {
''')
s.put('''                    if without_generic_metadata && generic_function(program, u, a, b, 0) {
''','''                    if refused(b) {
''')
s.save()
