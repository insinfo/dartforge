extension E on int { String o(int a, [int b = 20, int? c]) => '$this $a $b $c'; }
void main() { final dynamic d = 5.o; print([d(1), d(1, 2), d is String Function(int)]); }
