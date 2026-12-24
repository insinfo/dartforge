class Base {
  final Symbol? symbol;
  Base([this.symbol = #_own]);
  Base.named({this.symbol = #_own});

  bool get isOwn => symbol == #_own;
}

class Inside extends Base {
  Inside([super.symbol]);
}
