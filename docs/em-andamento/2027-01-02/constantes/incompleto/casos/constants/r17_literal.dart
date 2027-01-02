void main() {
  print(const <int>[...<int>[1, 2]]);
  print(identical(const <int>[...<int>[1, 2]], const <int>[1, 2]));
  print(const <int, int>{...<int, int>{1: 2}});
  print(const <int>{...<int>{1, 2}});
}
