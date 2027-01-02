const n = int.fromEnvironment('n');
void main() { Object o = <Object, int>{1: 1}; switch (o) { case {n: _, n: _}: print('a'); default: print('b'); } }
