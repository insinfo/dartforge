// Interfaces whose setters are implemented by plain fields in another library.
abstract class HasItems {
  List<int> get items;
  set items(List<int> v);
}

abstract class HasNames {
  abstract List<String> names;
}

void replaceItems(HasItems h, List<int> v) => h.items = v;
void replaceNames(HasNames h) => h.names = const ['const'];

extension Resetter on HasItems {
  void resetToFixed() {
    items = List.filled(1, 0);
  }
}
