// try/finally in a hot loop, without and with an exception.
int total = 0;
@pragma('vm:never-inline')
int body(int i) { try { return i ^ total; } finally { total += i & 7; } }
@pragma('vm:never-inline')
int nested(int i) { try { try { total += i; } finally { total ^= 3; } if (i & 1 == 0) return total; } finally { total++; } return -total; }
@pragma('vm:never-inline')
void thrower(int i) { try { if (i >= 0) throw 'x'; } finally { total += i & 7; } }
void main(List<String> a) {
  final n = int.parse(a[1]);
  switch (a[0]) {
    case 'plain': for (var i = 0; i < n; i++) { total += body(i) + nested(i); }
    case 'throw': for (var i = 0; i < n; i++) { try { thrower(i); } catch (e, s) { if (identical(e, s)) total++; } }
  }
  print(total);
}
