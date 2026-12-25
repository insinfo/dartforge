void other(dynamic r) {
  try {
    r._m(1, _n: 2);
  } catch (e) {
    print(e);
  }
  try {
    r._g;
  } catch (e) {
    print(e);
  }
  try {
    r._g = 1;
  } catch (e) {
    print(e);
  }
}

const otherM = #_m;

class OtherBase {
  void _m(int x, {int? n}) {}
  int _g = 0;
}
