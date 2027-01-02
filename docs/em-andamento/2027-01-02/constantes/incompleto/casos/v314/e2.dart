const dynamic dyn = 'a'; const dynamic nul = null; const bool yes = true;
Object c1() => const [if (dyn) 1];
Object c2() => const {if (dyn) 1};
Object c3() => const {if (dyn) 1: 2};
Object c4() => const [if (true) if (dyn) 1];
Object c5() => const [if (nul) 1];
Object c6() => const [1, if (false) 2 else if (dyn) 1];
Object c7() => const [if (yes) 1, if (bool.fromEnvironment('q')) 2];
bool r1(Object? o) { if (o case const [if (dyn) 1]) return true; return false; }
bool r2(Object? o) { if (o case const {if (dyn) 1}) return true; return false; }
bool r3(Object? o) { if (o case const {if (dyn) 1: 2}) return true; return false; }
bool r4(Object? o) { if (o case const (true ? null : {if (dyn) 1})) return true; return false; }
bool r5(Object? o) { if (o case const (true ? null : {if (dyn) 1: 2})) return true; return false; }
bool r6(Object? o) { if (o case const (true ? null : ([if (true) if (dyn) 1]))) return true; return false; }
bool r7(Object? o) { if (o case const (true ? null : (const [if (dyn) 1]))) return true; return false; }
bool r8(Object? o) { if (o case const (true ? null : ([1, if (false) 2 else if (nul) 1]))) return true; return false; }
bool r9(Object? o) { if (o case const (false ? [if (dyn) 1] : 1)) return true; return false; }
bool s0(Object? o) { if (o case const (true ? null : (const [if (false) (const [if (dyn) 1])]))) return true; return false; }
void main() {}
