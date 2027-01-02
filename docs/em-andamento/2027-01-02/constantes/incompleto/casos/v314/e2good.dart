const dynamic dyn = 'a'; const dynamic nul = null; const bool yes = true;
Object c7() => const [if (yes) 1, if (bool.fromEnvironment('q')) 2];
bool s0(Object? o) { if (o case const (true ? null : (const [if (false) (const [if (dyn) 1])]))) return true; return false; }
void main() {}
