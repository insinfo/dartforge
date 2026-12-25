class Base {
  Base();
  static String _log = '';
  static set _x(Object v) => _log += 'base._x= $v;';
  static int get _y => 1;
  static int _z = 2;
  static void useAll() {
    _x = 1;
    _z = _y + _z;
  }

  static String take() {
    final s = '$_log $_z';
    _log = '';
    return s;
  }
}

class Middle extends Base {}
