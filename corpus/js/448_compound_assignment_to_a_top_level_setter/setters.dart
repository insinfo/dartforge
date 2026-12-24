set split(int v) => print('split $v');

set once(int v) => print('once $v');

set wide(num v) => print('wide $v');

set absent(int? v) => print('absent $v');

int _whole = 3;
int get whole => _whole;
set whole(int v) {
  print('whole $v');
  _whole = v;
}

set shared(int v) => print('shared $v');
