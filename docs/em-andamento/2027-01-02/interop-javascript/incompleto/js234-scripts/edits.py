"""The edits of `native_class_by_tag!` (the text of main, or what an -O1 output has of it)."""
def edit(s):
    def r(a,b):
        nonlocal s
        assert s.count(a)==1,(s.count(a),a[:90]); s=s.replace(a,b)
    r('''guards = new WeakSet();
''','''guards = new WeakSet(), guarded = new WeakMap(), classOf = new WeakMap();
''')
    r('''        if (proto === limit) break;
        if (proto !== first)''','''        if (proto === limit) {
          if (lists) settle(first, proto, classOf.get(proto));
          break;
        }
        if (proto !== first)''')
    r('''        if (found) {
          mark(proto, found);
          return found;''','''        if (found) {
          if (lists) settle(first, proto, found);
          else mark(proto, found);
          return found;''')
    r('''    if (first !== null && !list) unknown.add(first);''','''    if (first !== null && !list && !(lists && limit)) unknown.add(first);''')
    r('''  // The names of the members that the classes from `type` up to `base` declare.
  const declared = (type, base, names) => {
    for (; typeof type == "function" && type !== base; type = Object.getPrototypeOf(type)) {
''','''  // In production the first object of a class installs it, and those above it before,
  // each with its own members. An object whose class the program does not have gets on
  // its prototype what the one above would look for at each use.
  const settle = (first, proto, found) => {
    const all = [];
    for (const each of chain(proto)) {
      if (own(each, key)) break;
      const type = each === proto ? found : own(each, tagKey) && Object.isExtensible(each) && classes.get(each[tagKey]);
      if (type && (each === proto || type.isPrototypeOf(found))) all.push([each, type]);
    }
    for (const [each, type] of all.reverse()) mark(each, type);
    if (first !== proto && !own(first, key) && Object.isExtensible(first)) {
      shield(first);
      look(first, found);
    }
  };
  // Puts on `proto` the members that a guard of above (`guard`) has for it.
  const shield = (proto) => {
    const below = [proto];
    for (const each of chain(Object.getPrototypeOf(proto))) {
      for (const [name, had] of guarded.get(each) || []) {
        if (!below.some((other) => own(other, name))) Object.defineProperty(proto, name, had);
      }
      below.push(each);
    }
  };
  // The names of the members that the classes from `type` up to `base` declare. `seen`:
  // the classes that `names` already has.
  const declared = (type, base, names, seen = new Set()) => {
    for (; typeof type == "function" && type !== base && !seen.has(type); type = Object.getPrototypeOf(type)) {
      seen.add(type);
''')
    r('''      guards.add(get);
''','''      guards.add(get);
      if (!guarded.has(proto)) guarded.set(proto, []);
      guarded.get(proto).push([name, had]);
''')
    r('''    install(peer, found);
    look(proto, found);
    if (!list) {
      const names = new Set();
      for (const type of classes.values()) if (found.isPrototypeOf(type)) declared(type, found, names);
''','''    install(peer, found);
    if (lists && !list) shield(proto);
    look(proto, found);
    if (!list) {
      const names = new Set(), seen = new Set();
      for (const type of classes.values()) if (found.isPrototypeOf(type)) declared(type, found, names, seen);
''')
    r('''  const look = (proto, found) => {
''','''  const look = (proto, found) => {
    classOf.set(proto, found);
''')
    return s
if __name__=='__main__':
    open('native.new.js','w').write(edit(open('native.old.js').read()))
