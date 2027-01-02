const none = <int>[];
const noneToo = none;
const base = <int>[1];
void main() {
  print(const <int>[...none, ...noneToo, ...base, ...none]);
  print(identical(const <int>[...none, ...noneToo, ...base, ...none], base));
  print(identical(const <int>[...none, ...noneToo], none));
}
