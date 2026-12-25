class P { String toString() => throw 'bad'; } void main() { throw ArgumentError.value(P(), 'n'); }
