const String _hidden = 'hidden';

class _Secret {
  final int code;
  const _Secret(this.code);
  @override
  String toString() => 'secret $code';
}

class Base {
  final Object? a, b, c;
  const Base([this.a = _hidden, this.b = const _Secret(7), this.c]);
  const Base.named({this.a = _hidden, this.b = const _Secret(8), this.c});
  const Base.mixed(this.a, {this.b = 'mixed', this.c = _hidden + '!'});
  Base.short([Object? x = 'short']) : this(x, 'after');
  static const int edge = 12;
  const Base.limit([this.a = edge, this.b = -edge]) : c = edge * 2;
}
