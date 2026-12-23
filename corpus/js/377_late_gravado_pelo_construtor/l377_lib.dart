// A private `late` field of another library, written by its own
// constructors; main.dart calls them, also through a subclass.
class LibD {
  late final int _d;
  LibD(int v) : _d = v;
  LibD.formal(this._d);
  int get d => _d;
  void write(int v) => _d = v;
}
