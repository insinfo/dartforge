extension E on int { String o(int a, [int b = 20, int? c]) => '$this $a $b $c'; String n(int a, {int b = 20, required int c}) => '$this $a $b $c'; }
void main() { final o = 5.o; print([o(1), o(1, 2), o(1, 2, 3)]); final q = 5.n; print([q(1, c: 3), q(1, c: 3, b: 2)]); }
