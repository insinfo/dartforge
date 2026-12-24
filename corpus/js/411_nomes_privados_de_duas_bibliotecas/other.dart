import 'main.dart';

class B extends A {
  B(this._y) : _x = 'x$_y', super(_y, [_y]);
  B._named(int n) : this(n + 100);

  /// None of these is a member of `A`.
  String _x;
  int get _kept => _data.n;
  set _kept(int v) => _data.n = v;
  final Data _data = Data();
  final List<int> _marks = [];
  List<int> get _all => _marks;
  void _reset() {}
  late int _lazy = -7;
  @pragma('dart2js:never-inline')
  String keptOther(int n) {
    _reset();
    _kept = n;
    _all.add(_kept);
    _lazy--;
    return '$_kept $_all $_lazy';
  }

  final int _y;
  final Map<String, int> _list = {};
  double _count = 0.5;

  String get _twice => '$_x$_x';
  set _twice(String v) => _x = v;
  String _add(int n) => '$_x+$n';
  String _none() => 'none$_y';
  String get _isBig => 'big$_y';
  int _wide = 1;

  @pragma('dart2js:never-inline')
  String other(int n) {
    _twice = 't$n';
    _list[_x] = n;
    _count += 1;
    return '$_x $_twice ${_add(n)} ${_none()} $_isBig ${_list.length} ${_count > 1}';
  }
}

class Data {
  int n = 0;
}

class C extends B {
  C(super.y);

  @override
  String _none() => 'C${super._none()}';
  @override
  String get _twice => 'C${super._twice}';
}

class Round implements Shape {
  final String _side = 'round';
  String _area(int n) => 'area$n';
  @override
  String get label => 'round $_side ${_area(1)}';
}

@pragma('dart2js:never-inline')
String readOther(B b) {
  b._list['k'] = 1;
  return '${b._x} ${b._twice} ${b._add(1)} ${b._none()} ${b._isBig} ${b._list} ${b._count > 1}';
}

@pragma('dart2js:never-inline')
int sum(B b) {
  final made = B._named(b._y);
  return made._y + made._x.length + b._list.length;
}
