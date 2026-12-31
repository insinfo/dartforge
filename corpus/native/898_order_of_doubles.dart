// `compareTo` between two doubles, or two ints, is computed in place: the order of
// NaN, of the zeros and of the infinities is that of the SDK. An argument seen by a
// wider type keeps its check.
import 'dart:typed_data';

@pragma('vm:never-inline')
int direct(double a, double b) => a.compareTo(b);

@pragma('vm:never-inline')
int wide(num a, num b) => a.compareTo(b);

@pragma('vm:never-inline')
int integers(int a, int b) => a.compareTo(b);

class Item {
  final int id, quantity;
  final double price;
  Item(this.id, this.quantity, this.price);
}

double withBits(int high, int low) =>
    (ByteData(8)..setUint32(0, high)..setUint32(4, low)).getFloat64(0);

void main() {
  final values = <double>[
    double.nan, -double.nan, withBits(0xFFF80000, 1), withBits(0x7FF80000, 7),
    0.0, -0.0, 1, -1, 1.5, double.infinity, double.negativeInfinity,
    double.minPositive, -double.minPositive, double.maxFinite, -double.maxFinite,
    9007199254740992, 0.1 + 0.2, 0.3,
  ];
  for (final a in values) {
    final row = [for (final b in values) direct(a, b)];
    final slow = [for (final b in values) wide(a, b)];
    print(row);
    for (var i = 0; i < row.length; i++) {
      if (row[i] != slow[i]) print('different at $a, ${values[i]}');
      if (row[i] != -direct(values[i], a)) print('asymmetric at $a, ${values[i]}');
    }
  }
  final ints = [0, 1, -1, 1 << 62, -(1 << 62), 0x7FFFFFFFFFFFFFFF, -0x8000000000000000];
  for (final a in ints) {
    print([for (final b in ints) integers(a, b)]);
  }
  print([1.0.compareTo(1), 1.5.compareTo(2), (-0.0).compareTo(0), 9007199254740992.0.compareTo(9007199254740993)]);

  final sorted = List.of(values)..sort((a, b) => a.compareTo(b));
  print(sorted);
  print(List.of(values)..sort());
  final items = [for (var i = 0; i < 400; i++) Item(i, i * 31 % 17, (i * 7919 % 101) / 7)]
    ..sort((a, b) {
      final c = a.quantity.compareTo(b.quantity);
      return c != 0 ? c : b.price.compareTo(a.price);
    });
  print([for (final i in items) i.id].join(' '));

  // The comparator of doubles on a list seen as one of a wider type.
  final List<Object?> seen = <Object?>[2.5, 1.5];
  try {
    (seen as dynamic).sort((double a, double b) => a.compareTo(b));
    print(seen);
  } on TypeError {
    print('comparator refused');
  }
  final Function compare = (double a, double b) => a.compareTo(b);
  for (final Object? other in <Object?>[2.0, 2, 'x', null]) {
    try {
      print(compare(1.0, other));
    } on TypeError {
      print('argument refused');
    }
  }
  final Comparable<dynamic> loose = 1.5;
  for (final Object? other in <Object?>[2.0, 1, 'x', null]) {
    try {
      print(loose.compareTo(other));
    } on TypeError {
      print('argument refused');
    }
  }
}
