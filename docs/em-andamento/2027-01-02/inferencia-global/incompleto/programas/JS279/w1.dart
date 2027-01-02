enum A { x(1), y(2); const A(this.n); final int n; }
void main() { for (final a in A.values) print(a.n); }
