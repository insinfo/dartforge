class Later {
  final int side;
  Later.named(this.side);
  factory Later.made(int side) => Later.named(side * 2);
  static String method(int i) => 'later $i';
  static String early(int i) => 'early $i';
}

String top(int i) => 'later top $i';
